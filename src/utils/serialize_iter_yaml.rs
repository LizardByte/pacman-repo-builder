use serde::Serialize;

pub fn serialize_iter_yaml(
    values: impl IntoIterator<Item = impl Serialize>,
) -> Result<String, serde_yaml_rust2::Error> {
    let mut result = String::new();

    for value in values {
        result += crate::yaml::to_string(&value)?.as_str();
    }

    Ok(result)
}
