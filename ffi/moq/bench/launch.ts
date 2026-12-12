// Opens a URL in a headless Chromium, Firefox, or WebKit on a fresh profile, as browser.ts and
// caller/size.ts run their pages.

import { mkdir } from "node:fs/promises";
import { join } from "node:path";

/** `browser` showing `url` on a new profile in `dir`, its stderr in `dir`/<browser>.log. */
export async function launch(browser: string, url: string, dir: string): Promise<{ proc: Bun.Subprocess; log: string }> {
	const profile = join(dir, "profile");
	await mkdir(profile, { recursive: true });
	const command = (() => {
		switch (browser) {
			// No sandbox: the page is our own, and CI runners refuse the user namespaces it needs.
			case "chromium":
				return ["chromium", "--headless", "--no-sandbox", "--no-first-run", `--user-data-dir=${profile}`, url];
			case "firefox":
				return ["firefox", "--headless", "--no-remote", "--profile", profile, url];
			// The `webkit-headless` the bench shell carries on Linux: Playwright's WPE build.
			case "webkit":
				return ["webkit-headless", url];
			default:
				throw new Error(`no browser ${browser}`);
		}
	})();
	// A first run's pages and checks stay out of the way of the one the command opens.
	await Bun.write(
		join(profile, "user.js"),
		[
			'user_pref("browser.shell.checkDefaultBrowser", false);',
			'user_pref("browser.startup.homepage_override.mstone", "ignore");',
			'user_pref("datareporting.policy.dataSubmissionEnabled", false);',
			'user_pref("toolkit.telemetry.reportingpolicy.firstRun", false);',
			'user_pref("app.update.disabledForTesting", true);',
		].join("\n"),
	);
	const log = join(dir, `${browser}.log`);
	return { proc: Bun.spawn(command, { stdout: "ignore", stderr: Bun.file(log) }), log };
}
