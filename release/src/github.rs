//! The GitHub REST and GraphQL APIs: releases, and the pull requests that land release commits.

use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::Deserialize;
use serde_json::{Value, json};

pub fn agent() -> ureq::Agent {
	ureq::Agent::config_builder()
		.http_status_as_error(false)
		.user_agent("rust2-release")
		.build()
		.into()
}

/// A response's status and body.
pub fn response(result: Result<ureq::http::Response<ureq::Body>, ureq::Error>, what: &str) -> Result<(u16, String)> {
	let mut response = result.with_context(|| what.to_string())?;
	let body = response
		.body_mut()
		.read_to_string()
		.with_context(|| format!("reading the response to {what}"))?;
	Ok((response.status().as_u16(), body))
}

/// One repository on GitHub.
pub struct GitHub {
	api: String,
	graphql: String,
	repo: String,
	token: String,
	agent: ureq::Agent,
}

/// What a GitHub Release's generated notes cover, after its own text.
pub enum Generated<'a> {
	/// None: the text is the whole release.
	None,
	/// The changes since this tag.
	Since(&'a str),
	/// Everything GitHub finds, for a crate's first tag.
	All,
}

/// How a pull request into a branch lands.
#[derive(Clone, Copy, Debug)]
pub struct Landing {
	pub method: MergeMethod,
	/// Through the branch's merge queue, rather than merged directly.
	pub queue: bool,
}

/// Where a pull request stands on landing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Merging {
	/// In its base's merge queue.
	Queued,
	/// Set to land once its checks pass.
	AutoMerge,
	/// Mergeable now, which auto-merge refuses.
	Ready,
	/// Waiting on checks, reviews, or a conflict.
	Waiting,
}

/// How a pull request lands on its base, as GraphQL's `PullRequestMergeMethod` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MergeMethod {
	Merge,
	Squash,
	Rebase,
}

impl MergeMethod {
	fn name(self) -> &'static str {
		match self {
			Self::Merge => "MERGE",
			Self::Squash => "SQUASH",
			Self::Rebase => "REBASE",
		}
	}
}

impl GitHub {
	pub fn from_env() -> Result<Self> {
		let api = std::env::var("GITHUB_API_URL")
			.unwrap_or_else(|_| "https://api.github.com".into())
			.trim_end_matches('/')
			.to_string();
		Ok(GitHub {
			graphql: std::env::var("GITHUB_GRAPHQL_URL").unwrap_or_else(|_| format!("{api}/graphql")),
			api,
			repo: std::env::var("GITHUB_REPOSITORY").context("GITHUB_REPOSITORY (owner/name) is unset")?,
			token: std::env::var("GITHUB_TOKEN").context("GITHUB_TOKEN is unset")?,
			agent: agent(),
		})
	}

	/// The repository, as `owner/name`.
	pub fn repo(&self) -> &str {
		&self.repo
	}

	fn get(&self, path: &str) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
		self.agent
			.get(&self.repo_url(path))
			.header("Authorization", &format!("Bearer {}", self.token))
			.header("Accept", "application/vnd.github+json")
	}

	/// GET `url` (absolute or under the API) as JSON, failing on any status but 200.
	fn json<T: serde::de::DeserializeOwned>(&self, url: &str, what: &str) -> Result<T> {
		let (status, body) = response(
			self.agent
				.get(url)
				.header("Authorization", &format!("Bearer {}", self.token))
				.header("Accept", "application/vnd.github+json")
				.call(),
			what,
		)?;
		ensure!(status == 200, "{what}: HTTP {status}: {body}");
		serde_json::from_str(&body).with_context(|| format!("parsing {what}"))
	}

	/// Every page of a listing under the repository, `query` already holding its filters.
	fn pages<T: serde::de::DeserializeOwned>(&self, path: &str, query: &str, what: &str) -> Result<Vec<T>> {
		let mut all = Vec::new();
		for page in 1.. {
			let items: Vec<T> = self.json(
				&self.repo_url(&format!("{path}?{query}&per_page=100&page={page}")),
				what,
			)?;
			let last = items.len() < 100;
			all.extend(items);
			if last {
				break;
			}
		}
		Ok(all)
	}

	fn repo_url(&self, path: &str) -> String {
		format!("{}/repos/{}/{path}", self.api, self.repo)
	}

	/// The id of the GitHub account `login`, for its `noreply` commit email.
	pub fn user_id(&self, login: &str) -> Result<u64> {
		#[derive(Deserialize)]
		struct User {
			id: u64,
		}
		let user: User = self.json(&format!("{}/users/{login}", self.api), &format!("looking up {login}"))?;
		Ok(user.id)
	}

	/// The open pull requests into `base`.
	pub fn open_pulls(&self, base: &str) -> Result<Vec<Pull>> {
		self.pages(
			"pulls",
			&format!("state=open&base={}", encode(base)),
			&format!("listing the open pull requests into {base}"),
		)
	}

	/// The merged pull request from this repository's branch `head` into `base` that landed as
	/// `sha`. Closed pull requests are listed by head branch, since `commits/{sha}/pulls` omits
	/// merged ones off the default branch.
	pub fn merged_pull(&self, base: &str, head: &str, sha: &str) -> Result<Option<Pull>> {
		let owner = self.repo.split_once('/').map_or(self.repo.as_str(), |(owner, _)| owner);
		let pulls: Vec<Pull> = self.pages(
			"pulls",
			&format!(
				"state=closed&base={}&head={}",
				encode(base),
				encode(&format!("{owner}:{head}"))
			),
			&format!("listing the closed pull requests from {head} into {base}"),
		)?;
		Ok(pulls
			.into_iter()
			.find(|p| p.merged_at.is_some() && p.merge_commit_sha.as_deref() == Some(sha)))
	}

	fn send(&self, method: &str, url: &str, body: Value, what: &str) -> Result<(u16, String)> {
		let request = ureq::http::Request::builder()
			.method(method)
			.uri(url)
			.header("Authorization", format!("Bearer {}", self.token))
			.header("Accept", "application/vnd.github+json")
			.header("Content-Type", "application/json")
			.body(body.to_string())
			.context("building a GitHub request")?;
		response(self.agent.run(request), what)
	}

	fn post(&self, path: &str, body: Value, what: &str) -> Result<(u16, String)> {
		self.send("POST", &self.repo_url(path), body, what)
	}

	/// Open a pull request from this repository's branch `head` into `base`.
	pub fn create_pull(&self, base: &str, head: &str, title: &str, body: &str) -> Result<Pull> {
		let what = format!("opening a pull request from {head} into {base}");
		let (status, response) = self.post(
			"pulls",
			json!({"base": base, "head": head, "title": title, "body": body}),
			&what,
		)?;
		ensure!(status == 201, "{what}: HTTP {status}: {response}");
		serde_json::from_str(&response).with_context(|| format!("parsing {what}"))
	}

	/// Set an open pull request's fields, such as `{"state": "closed"}`.
	pub fn update_pull(&self, number: u64, fields: Value) -> Result<()> {
		let what = format!("updating pull request #{number}");
		let (status, response) = self.send("PATCH", &self.repo_url(&format!("pulls/{number}")), fields, &what)?;
		ensure!(status == 200, "{what}: HTTP {status}: {response}");
		Ok(())
	}

	/// How a pull request into `branch` lands: through its merge queue with the queue's method, or
	/// directly with the one method both the branch's rules and the repository allow.
	pub fn landing(&self, branch: &str) -> Result<Landing> {
		#[derive(Deserialize)]
		struct Rule {
			#[serde(rename = "type")]
			kind: String,
			#[serde(default)]
			parameters: Value,
		}
		#[derive(Deserialize)]
		struct Repository {
			allow_merge_commit: bool,
			allow_squash_merge: bool,
			allow_rebase_merge: bool,
		}
		let rules: Vec<Rule> = self.json(
			&self.repo_url(&format!("rules/branches/{}", encode(branch))),
			&format!("reading {branch}'s rules"),
		)?;
		if let Some(queue) = rules.iter().find(|r| r.kind == "merge_queue") {
			let method = serde_json::from_value(queue.parameters["merge_method"].clone())
				.with_context(|| format!("reading {branch}'s merge queue method"))?;
			return Ok(Landing { method, queue: true });
		}
		let repository: Repository = self.json(
			&format!("{}/repos/{}", self.api, self.repo),
			&format!("reading {}'s merge settings", self.repo),
		)?;
		let mut methods: Vec<MergeMethod> = [
			(repository.allow_merge_commit, MergeMethod::Merge),
			(repository.allow_squash_merge, MergeMethod::Squash),
			(repository.allow_rebase_merge, MergeMethod::Rebase),
		]
		.into_iter()
		.filter_map(|(allowed, method)| allowed.then_some(method))
		.collect();
		for rule in rules.iter().filter(|r| r.kind == "pull_request") {
			if let Some(allowed) = rule.parameters["allowed_merge_methods"].as_array() {
				methods.retain(|m| {
					allowed
						.iter()
						.any(|a| a.as_str().is_some_and(|a| a.eq_ignore_ascii_case(m.name())))
				});
			}
		}
		match methods[..] {
			[method] => Ok(Landing { method, queue: false }),
			_ => bail!(
				"auto-merging the fix release into {branch} needs one merge method, but {branch} has no merge queue and allows {methods:?}: add a merge queue or allow one method"
			),
		}
	}

	/// POST a GraphQL `query` with `variables`, returning its `data`.
	fn graphql(&self, query: &str, variables: Value, what: &str) -> Result<Value> {
		let (status, response) = self.send(
			"POST",
			&self.graphql,
			json!({"query": query, "variables": variables}),
			what,
		)?;
		ensure!(status == 200, "{what}: HTTP {status}: {response}");
		let mut response: Value = serde_json::from_str(&response).with_context(|| format!("parsing {what}"))?;
		if let Some(errors) = response.get("errors") {
			bail!("{what}: {errors}");
		}
		Ok(response["data"].take())
	}

	/// Where pull request `node_id` stands on landing.
	pub fn merging(&self, number: u64, node_id: &str) -> Result<Merging> {
		#[derive(Deserialize)]
		#[serde(rename_all = "camelCase")]
		struct Node {
			is_in_merge_queue: bool,
			auto_merge_request: Option<Value>,
			merge_state_status: String,
		}
		let query = "query($id: ID!) { node(id: $id) { ... on PullRequest { isInMergeQueue autoMergeRequest { enabledAt } mergeStateStatus } } }";
		let what = format!("reading pull request #{number}'s merge state");
		let data = self.graphql(query, json!({"id": node_id}), &what)?;
		let node: Node = serde_json::from_value(data["node"].clone()).with_context(|| format!("parsing {what}"))?;
		Ok(if node.is_in_merge_queue {
			Merging::Queued
		} else if node.auto_merge_request.is_some() {
			Merging::AutoMerge
		} else if matches!(node.merge_state_status.as_str(), "CLEAN" | "HAS_HOOKS" | "UNSTABLE") {
			Merging::Ready
		} else {
			Merging::Waiting
		})
	}

	/// Merge pull request `node_id` once its checks pass, through the merge queue if its base has one.
	pub fn enable_auto_merge(&self, number: u64, node_id: &str, method: MergeMethod) -> Result<()> {
		let query = "mutation($id: ID!, $method: PullRequestMergeMethod!) { enablePullRequestAutoMerge(input: {pullRequestId: $id, mergeMethod: $method}) { clientMutationId } }";
		self.graphql(
			query,
			json!({"id": node_id, "method": method.name()}),
			&format!("enabling auto-merge on pull request #{number}"),
		)?;
		Ok(())
	}

	/// Add pull request `node_id`, ready to land, to its base's merge queue.
	pub fn enqueue(&self, number: u64, node_id: &str) -> Result<()> {
		let query = "mutation($id: ID!) { enqueuePullRequest(input: {pullRequestId: $id}) { clientMutationId } }";
		self.graphql(
			query,
			json!({"id": node_id}),
			&format!("adding pull request #{number} to the merge queue"),
		)?;
		Ok(())
	}

	/// Merge pull request `number`, ready to land, into a base with no merge queue.
	pub fn merge_pull(&self, number: u64, method: MergeMethod) -> Result<()> {
		let what = format!("merging pull request #{number}");
		let (status, response) = self.send(
			"PUT",
			&self.repo_url(&format!("pulls/{number}/merge")),
			json!({"merge_method": method.name().to_ascii_lowercase()}),
			&what,
		)?;
		ensure!(status == 200, "{what}: HTTP {status}: {response}");
		Ok(())
	}

	pub fn release_exists(&self, tag: &str) -> Result<bool> {
		let what = format!("looking up the GitHub Release {tag}");
		match response(self.get(&format!("releases/tags/{tag}")).call(), &what)? {
			(200, _) => Ok(true),
			(404, _) => Ok(false),
			(status, body) => bail!("{what}: HTTP {status}: {body}"),
		}
	}

	/// A release of `tag` whose notes are `notes`, then the notes `generated` asks GitHub for.
	pub fn create_release(&self, tag: &str, version: &Version, notes: &str, generated: Generated) -> Result<()> {
		let mut body = notes.trim_end().to_string();
		// One crate's release never takes the repository's Latest badge, which a batch would
		// otherwise hand to whichever crate released last.
		let mut request = json!({
			"tag_name": tag,
			"name": tag,
			"prerelease": !version.pre.is_empty(),
			"make_latest": "false",
		});
		match generated {
			Generated::None => {}
			Generated::Since(previous) => {
				let what = format!("generating notes for {tag}");
				let (status, generated) = self.post(
					"releases/generate-notes",
					json!({"tag_name": tag, "previous_tag_name": previous}),
					&what,
				)?;
				ensure!(status == 200, "{what}: HTTP {status}: {generated}");
				#[derive(Deserialize)]
				struct Notes {
					body: String,
				}
				let generated: Notes = serde_json::from_str(&generated).with_context(|| format!("parsing {what}"))?;
				if !body.is_empty() {
					body.push_str("\n\n");
				}
				body.push_str(&generated.body);
			}
			// GitHub prepends a given body to the notes it generates.
			Generated::All => request["generate_release_notes"] = true.into(),
		}
		if !body.is_empty() {
			request["body"] = body.into();
		}
		let what = format!("creating the GitHub Release {tag}");
		let (status, response) = self.post("releases", request, &what)?;
		match status {
			201 => Ok(()),
			// Made concurrently by another run.
			422 if self.release_exists(tag)? => Ok(()),
			_ => bail!("{what}: HTTP {status}: {response}"),
		}
	}
}

/// Percent-encode a query value.
fn encode(value: &str) -> String {
	value
		.bytes()
		.map(|b| match b {
			b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
			_ => format!("%{b:02X}"),
		})
		.collect()
}

#[derive(Debug, Deserialize)]
pub struct Login {
	pub login: String,
}

#[derive(Debug, Deserialize)]
pub struct Repo {
	pub full_name: String,
}

#[derive(Debug, Deserialize)]
pub struct Head {
	#[serde(rename = "ref")]
	pub name: String,
	pub sha: String,
	/// `None` once the head's fork is deleted.
	pub repo: Option<Repo>,
}

/// A pull request, as the REST API lists it.
#[derive(Debug, Deserialize)]
pub struct Pull {
	pub number: u64,
	pub node_id: String,
	pub user: Login,
	pub head: Head,
	pub merged_at: Option<String>,
	pub merge_commit_sha: Option<String>,
}

impl Pull {
	/// Whether `bot` opened it from this repository's branch `head`.
	pub fn opened_by(&self, bot: &str, repo: &str, head: &str) -> bool {
		self.user.login == bot && self.head.name == head && self.head.repo.as_ref().is_some_and(|r| r.full_name == repo)
	}
}
