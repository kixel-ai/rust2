use super::*;

#[test]
fn comments_go_strings_stay() {
	let source = r###"/* Docs. */
#define API_NAME "/* not a comment */"

// Line.
void api_f(void); /* trailing */
"###;
	assert_eq!(
		header(source).unwrap(),
		r###"#define API_NAME "/* not a comment */"
void api_f(void);
"###
	);
}
