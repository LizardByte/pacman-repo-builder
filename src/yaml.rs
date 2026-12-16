//! Use one document per manifest or state file and emit lintable block YAML.

use serde::{de::DeserializeOwned, Serialize};
use serde_yaml_rust2::{Deserializer, Error, Result, SerializeOptions};
use std::io::{Read, Write};

/// The adapter's default reader takes only the first document. Reject any
/// additional documents instead of silently ignoring part of a manifest.
pub(crate) fn from_reader<R: Read, T: DeserializeOwned>(reader: R) -> Result<T> {
    let source = std::io::read_to_string(reader).map_err(|error| Error::new(error.to_string()))?;
    let [document] = Deserializer::from_str_documents(&source)?
        .try_into()
        .map_err(|_| Error::new("expected exactly one YAML document"))?;
    T::deserialize(document)
}

fn options() -> SerializeOptions {
    SerializeOptions::new().document_start(true)
}

pub(crate) fn to_string(value: &impl Serialize) -> Result<String> {
    serde_yaml_rust2::to_string_with_options(value, &options())
}

pub(crate) fn to_writer(writer: impl Write, value: &impl Serialize) -> Result<()> {
    serde_yaml_rust2::to_writer_with_options(writer, value, &options())
}

#[cfg(test)]
mod tests {
    use super::{from_reader, to_string, to_writer};
    use std::collections::BTreeMap;

    #[test]
    fn reformat_legacy_lists_without_changing_string_values() {
        let old = b"members:\n- 'false'\n- '123'\n- 'foo: bar'\n";
        let members: BTreeMap<String, Vec<String>> = from_reader(&old[..]).unwrap();
        assert_eq!(members["members"], ["false", "123", "foo: bar"]);

        let text = to_string(&members).unwrap();
        assert!(text.starts_with("---\nmembers:\n  - "));
        assert!(text.ends_with('\n'));
        let mut bytes = Vec::new();
        to_writer(&mut bytes, &members).unwrap();
        assert_eq!(bytes, text.as_bytes());
        assert_eq!(
            from_reader::<_, BTreeMap<String, Vec<String>>>(&bytes[..]).unwrap(),
            members
        );
    }

    #[test]
    fn reject_missing_malformed_and_multiple_documents() {
        for input in ["", "[", "---\nfirst\n---\nsecond\n"] {
            assert!(from_reader::<_, String>(input.as_bytes()).is_err());
        }
        assert!(from_reader::<_, String>(&[0xff][..]).is_err());
    }
}
