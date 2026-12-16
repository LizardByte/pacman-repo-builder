use itertools::Either;
use serde::de::DeserializeOwned;
use serde_yaml_rust2::{Deserializer, Error};

pub fn deserialize_multi_docs_yaml<Value: DeserializeOwned>(
    yaml: &str,
) -> impl Iterator<Item = Result<Value, Error>> {
    match Deserializer::from_str_documents(yaml) {
        Ok(documents) => Either::Left(documents.into_iter().map(Value::deserialize)),
        Err(error) => Either::Right(std::iter::once(Err(error))),
    }
}

#[test]
fn read_document_markers_with_comments_and_windows_line_endings() {
    let input = "--- # first\r\none\r\n--- # second\r\ntwo\r\n";
    let values = deserialize_multi_docs_yaml::<String>(input)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(values, ["one", "two"]);
    assert!(deserialize_multi_docs_yaml::<String>("[")
        .next()
        .unwrap()
        .is_err());
}
