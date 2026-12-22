//! JSON containers shared by the response models.

use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;

use serde::de::{DeserializeOwned, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;

/// A definition's glossary, kept as the JSON text Yomitan sent (an array).
///
/// Glossaries are most of a `/termEntries` response and are usually handed to a
/// renderer as is, so they are not parsed up front. This costs one allocation
/// per definition instead of one per node. Use [`Glossary::parse`] to read one.
///
/// Equality compares the JSON text.
#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Glossary(Box<RawValue>);

impl Glossary {
    /// The JSON text.
    pub fn as_str(&self) -> &str {
        self.0.get()
    }

    /// Parses the glossary, e.g. into a `Vec<serde_json::Value>` or your own type.
    pub fn parse<'a, T: Deserialize<'a>>(&'a self) -> serde_json::Result<T> {
        serde_json::from_str(self.as_str())
    }
}

impl Default for Glossary {
    fn default() -> Self {
        Self(RawValue::from_string("[]".into()).expect("valid JSON"))
    }
}

impl PartialEq for Glossary {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl fmt::Debug for Glossary {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A list whose malformed items were skipped instead of failing the response.
///
/// Dereferences to a slice of the items that could be read. Only items with
/// unexpected contents are skipped; a response that isn't valid JSON still fails.
#[derive(Debug, Clone, PartialEq)]
pub struct Lenient<T> {
    pub items: Vec<T>,
    /// Why each skipped item could not be read, starting with its index in the list.
    pub skipped: Vec<String>,
}

impl<T> Default for Lenient<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            skipped: Vec::new(),
        }
    }
}

impl<T> Deref for Lenient<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.items
    }
}

impl<T> IntoIterator for Lenient<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Lenient<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T: Serialize> Serialize for Lenient<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.items.serialize(serializer)
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Lenient<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ItemsVisitor<T>(PhantomData<T>);

        impl<'de, T: DeserializeOwned> Visitor<'de> for ItemsVisitor<T> {
            type Value = Lenient<T>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON array")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut list = Lenient::default();
                let mut index = 0;
                while let Some(item) = seq.next_element::<Box<RawValue>>()? {
                    match serde_json::from_str(item.get()) {
                        Ok(item) => list.items.push(item),
                        Err(error) => list.skipped.push(format!("item {index}: {error}")),
                    }
                    index += 1;
                }
                Ok(list)
            }
        }

        deserializer.deserialize_seq(ItemsVisitor(PhantomData))
    }
}
