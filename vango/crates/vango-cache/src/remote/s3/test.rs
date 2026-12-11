use std::time::{Duration, UNIX_EPOCH};

use super::*;

fn example() -> Credentials {
	Credentials {
		access: "AKIAIOSFODNN7EXAMPLE".into(),
		secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
		token: None,
	}
}

/// The "GET Object" example from AWS's SigV4 header-signing documentation.
#[test]
fn signs_amazons_get_object_example() {
	let headers = [
		("host", "examplebucket.s3.amazonaws.com"),
		("range", "bytes=0-9"),
		("x-amz-content-sha256", EMPTY),
		("x-amz-date", "20130524T000000Z"),
	];
	let request = Canonical {
		method: "GET",
		uri: "/test.txt",
		query: "",
		headers: &headers,
		payload: EMPTY,
		date: "20130524T000000Z",
	};
	assert_eq!(
		authorization(&example(), "us-east-1", &request),
		"AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, \
		 SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, \
		 Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
	);
}

/// The "GET Bucket (List Objects)" example, which signs a query string.
#[test]
fn signs_amazons_list_objects_example() {
	let headers = [
		("host", "examplebucket.s3.amazonaws.com"),
		("x-amz-content-sha256", EMPTY),
		("x-amz-date", "20130524T000000Z"),
	];
	let request = Canonical {
		method: "GET",
		uri: "/",
		query: "max-keys=2&prefix=J",
		headers: &headers,
		payload: EMPTY,
		date: "20130524T000000Z",
	};
	assert!(
		authorization(&example(), "us-east-1", &request)
			.ends_with("Signature=34b48302e7b5fa45bde8084f4b7868a86f0a534bc59db6670ed5711ef69dc6f7")
	);
}

#[test]
fn formats_amz_dates() {
	assert_eq!(
		amz_date(UNIX_EPOCH + Duration::from_secs(1_369_353_600)),
		"20130524T000000Z"
	);
	assert_eq!(
		amz_date(UNIX_EPOCH + Duration::from_secs(951_825_599)),
		"20000229T115959Z"
	);
	assert_eq!(
		amz_date(UNIX_EPOCH + Duration::from_secs(4_107_542_399)),
		"21000228T235959Z"
	);
}

#[test]
fn encodes_only_reserved_characters() {
	assert_eq!(encode("a-b_c.d~e/f g"), "a-b_c.d~e%2Ff%20g");
}

#[test]
fn reads_listing_keys() {
	let listing = "<ListBucketResult><Contents><Key>a/1</Key><Size>1</Size></Contents>\
		<Contents><Key>a/2</Key></Contents></ListBucketResult>";
	assert_eq!(keys(listing).collect::<Vec<_>>(), ["a/1", "a/2"]);
}

#[test]
fn addresses_buckets_by_endpoint() {
	let aws = Client::new("s3://cache/ci/", None, "us-west-2".into(), example()).unwrap();
	assert_eq!(
		(aws.origin.as_str(), aws.root.as_str(), aws.prefix.as_str()),
		("https://cache.s3.us-west-2.amazonaws.com", "/", "ci/")
	);
	let r2 = Client::new(
		"s3://cache",
		Some("https://account.r2.cloudflarestorage.com"),
		"auto".into(),
		example(),
	)
	.unwrap();
	assert_eq!(
		(r2.host.as_str(), r2.root.as_str(), r2.prefix.as_str()),
		("account.r2.cloudflarestorage.com", "/cache/", "")
	);
	for url in ["s3://Cache", "s3://cache//x", "s3://cache/a b", "http://cache"] {
		assert!(Client::new(url, None, "us-east-1".into(), example()).is_err(), "{url}");
	}
}
