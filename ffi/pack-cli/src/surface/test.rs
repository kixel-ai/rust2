use super::*;

#[test]
fn scoped_updates() -> Result<()> {
	let tmp = tempfile::tempdir()?;
	let api = tmp.path().join("api/c.h");
	let moq = tmp.path().join("moq/c.h");
	let render = |path: &Path, check| snapshots(vec![(path.to_owned(), "new\n".into())], check);
	render(&moq, false)?;
	assert!(render(&api, true).is_err());
	assert!(!api.exists());
	render(&api, false)?;
	let stale = api.with_file_name("old.h");
	fs::write(&stale, "old")?;
	assert!(render(&api, true).is_err());
	assert!(stale.exists());
	render(&api, false)?;
	assert!(!stale.exists());
	render(&moq, true)?;
	render(&api, true)
}

#[test]
fn declarations_require_local_std_and_check_imports() -> Result<()> {
	let tmp = tempfile::tempdir()?;
	let root = tmp.path().join("node");
	let web = tmp.path().join("web");
	fs::create_dir(&root)?;
	fs::create_dir(&web)?;
	let render = || typescript(&root, Some(tmp.path()));
	fs::write(root.join("a.d.ts"), "export declare const stale: number;")?;
	assert!(render().is_err());
	fs::write(root.join("a.ts"), "export { n } from '@rust2/std';")?;
	fs::write(
		root.join("b.ts"),
		"import { n } from './a.ts'; export const x: number = n;",
	)?;
	assert!(render().is_err());
	fs::write(web.join("std.d.ts"), "export declare const n: string;")?;
	assert!(render().is_err());
	fs::write(web.join("std.d.ts"), "export declare const n: number;")?;
	assert_eq!(
		render()?,
		"// a.ts\nexport { n } from '@rust2/std';\n\n// b.ts\nexport declare const x: number;\n"
	);
	Ok(())
}
