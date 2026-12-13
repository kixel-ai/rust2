struct RequiresCopy<T: Copy>(T);
struct Invalid(RequiresCopy<String>);

#[test]
fn pass() {}
