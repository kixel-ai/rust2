# [XS] Go std package host

## Goal

`rust2.kixel.ai` serves [`ffi/release/site`](/ffi/release/site), whose `go-import` page names rust2-std's Go module `rust2.kixel.ai/std` (the directory `ffi/runtime/go/std`, tagged `ffi/runtime/go/std/v<version>`), so `go get rust2.kixel.ai/std` and Go's module mirror resolve it. Until then std.yml's Go job tags each version but fails asking the mirror for it, and no tagged export's Go module resolves.

## Waiting

- Maintainer (PC): Host `ffi/release/site` at `rust2.kixel.ai` (kixel.ai's DNS is on Cloudflare). From a rust2 checkout on main: `nix shell nixpkgs#wrangler -c wrangler login` with the Cloudflare account holding kixel.ai; `nix shell nixpkgs#wrangler -c wrangler pages project create rust2-kixel-ai --production-branch main`; `nix shell nixpkgs#wrangler -c wrangler pages deploy ffi/release/site --project-name rust2-kixel-ai --branch main`; then in the Cloudflare dashboard, Workers & Pages, `rust2-kixel-ai`, Custom domains, set up `rust2.kixel.ai`, which adds the proxied CNAME `rust2` to `rust2-kixel-ai.pages.dev`. Redeploy whenever `site/` changes (a new ABI's `std/v<N>.html`). Verify: `curl -s 'https://rust2.kixel.ai/std?go-get=1' | grep go-import` prints the meta tag; then re-run std.yml's failed Go job, if any.
