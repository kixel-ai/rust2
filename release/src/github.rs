//! The GitHub REST API: releases, commits, and pull requests.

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

/// One repository on GitHub, through the REST API.
pub struct GitHub {
	api: String,
	repo: String,
	token: String,
	agent: ureq::Agent,
}

impl GitHub {
	pub fn from_env() -> Result<Self> {
		Ok(GitHub {
			api: std::env::var("GITHUB_API_URL")
				.unwrap_or_else(|_| "https://api.github.com".into())
				.trim_end_matches('/')
				.to_string(),
			repo: std::env::var("GITHUB_REPOSITORY").context("GITHUB_REPOSITORY (owner/name) is unset")?,
			token: std::env::var("GITHUB_TOKEN").context("GITHUB_TOKEN is unset")?,
			agent: agent(),
		})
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

	/// The GitHub account a commit's author email belongs to, if any.
	pub fn author(&self, sha: &str) -> Result<Option<String>> {
		#[derive(Deserialize)]
		struct Commit {
			author: Option<Login>,
		}
		let commit: Commit = self.json(
			&self.repo_url(&format!("commits/{sha}")),
			&format!("looking up commit {sha}"),
		)?;
		Ok(commit.author.map(|a| a.login))
	}

	/// The pull requests GitHub associates with a commit, merged ones included.
	pub fn pulls_of(&self, sha: &str) -> Result<Vec<Pull>> {
		self.json(
			&self.repo_url(&format!("commits/{sha}/pulls?per_page=100")),
			&format!("listing the pull requests of {sha}"),
		)
	}

	/// The open pull request from this repository's `head` branch into `base`, if any.
	pub fn open_pull(&self, head: &str, base: &str) -> Result<Option<Pull>> {
		let owner = self.repo.split('/').next().unwrap_or_default();
		let pulls: Vec<Pull> = self.json(
			&self.repo_url(&format!("pulls?state=open&head={owner}:{head}&base={base}")),
			&format!("looking up the open pull request from {head}"),
		)?;
		Ok(pulls.into_iter().next())
	}

	/// Open a pull request from `head` into `base`, returning its URL.
	pub fn create_pull(&self, head: &str, base: &str, title: &str, body: &str) -> Result<String> {
		let what = format!("opening a pull request from {head} into {base}");
		let (status, response) = self.post(
			"pulls",
			json!({"head": head, "base": base, "title": title, "body": body}),
			&what,
		)?;
		ensure!(status == 201, "{what}: HTTP {status}: {response}");
		let pull: Pull = serde_json::from_str(&response).with_context(|| format!("parsing {what}"))?;
		Ok(pull.html_url)
	}

	/// Replace an open pull request's title and body.
	pub fn update_pull(&self, number: u64, title: &str, body: &str) -> Result<()> {
		let what = format!("updating pull request #{number}");
		let (status, response) = response(
			self.agent
				.patch(&self.repo_url(&format!("pulls/{number}")))
				.header("Authorization", &format!("Bearer {}", self.token))
				.header("Accept", "application/vnd.github+json")
				.header("Content-Type", "application/json")
				.send(json!({"title": title, "body": body}).to_string()),
			&what,
		)?;
		ensure!(status == 200, "{what}: HTTP {status}: {response}");
		Ok(())
	}

	fn post(&self, path: &str, body: Value, what: &str) -> Result<(u16, String)> {
		response(
			self.agent
				.post(&self.repo_url(path))
				.header("Authorization", &format!("Bearer {}", self.token))
				.header("Accept", "application/vnd.github+json")
				.header("Content-Type", "application/json")
				.send(body.to_string()),
			what,
		)
	}

	pub fn release_exists(&self, tag: &str) -> Result<bool> {
		let what = format!("looking up the GitHub Release {tag}");
		match response(self.get(&format!("releases/tags/{tag}")).call(), &what)? {
			(200, _) => Ok(true),
			(404, _) => Ok(false),
			(status, body) => bail!("{what}: HTTP {status}: {body}"),
		}
	}

	/// A release of `tag`, its notes `notes` then GitHub's generated ones since `previous`.
	pub fn create_release(
		&self,
		tag: &str,
		version: &Version,
		previous: Option<&str>,
		notes: Option<&str>,
	) -> Result<()> {
		let mut body = notes.unwrap_or_default().trim_end().to_string();
		// One crate's release never takes the repository's Latest badge, which a batch would
		// otherwise hand to whichever crate released last.
		let mut request = json!({
			"tag_name": tag,
			"name": tag,
			"prerelease": !version.pre.is_empty(),
			"make_latest": "false",
		});
		if let Some(previous) = previous {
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
		} else {
			// GitHub prepends a given body to the notes it generates.
			request["generate_release_notes"] = true.into();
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

#[derive(Deserialize)]
pub struct Login {
	pub login: String,
}

#[derive(Deserialize)]
pub struct Branch {
	#[serde(rename = "ref")]
	pub name: String,
}

/// A pull request, as the REST API lists it.
#[derive(Deserialize)]
pub struct Pull {
	pub number: u64,
	pub html_url: String,
	pub user: Login,
	pub head: Branch,
	pub base: Branch,
	pub merged_at: Option<String>,
	pub merge_commit_sha: Option<String>,
}
