use super::*;

#[test]
fn rounds_use_the_nearest_rank_and_half_the_iqr() {
	assert_eq!(cell(&[1., 4., 2., 3.], 4).unwrap(), (3., "3 ±17%".into()));
	assert_eq!(cell(&[12345.], 1).unwrap().1, "12300 ±0.0%");
	assert!(cell(&[2.], 2).is_err());
	assert!(cell(&[f64::NAN], 1).is_err());
}
