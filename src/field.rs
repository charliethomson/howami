use std::path::PathBuf;

use chrono::Local;

pub trait FieldValueFactory: Fn() -> FieldValue {}
impl<F: Fn() -> FieldValue> FieldValueFactory for F {}

pub enum FieldValue {
    Bool(bool),
    Int {
        value: isize,
        min: Option<isize>,
        max: Option<isize>,
    },
    Mood {
        value: Option<usize>,
    },
    Optional(
        Option<Box<FieldValue>>,
        Box<dyn FieldValueFactory + 'static>,
    ),
    Static(String),
}
// TODO: impl Debug for FieldValue
impl FieldValue {
    pub fn optional_with<T, F: FieldValueFactory + 'static>(
        value: Option<T>,
        mapper: fn(T) -> FieldValue,
        factory: F,
    ) -> Self {
        Self::optional(value.map(mapper), factory)
    }
    pub fn optional<F: FieldValueFactory + 'static>(value: Option<FieldValue>, factory: F) -> Self {
        FieldValue::Optional(value.map(Box::new), Box::new(factory))
    }

    pub fn is_static(&self) -> bool {
        matches!(self, FieldValue::Static(_))
    }

    pub fn modify(&mut self, direction: isize) {
        match self {
            FieldValue::Bool(v) => *v = !*v,
            FieldValue::Int { value, min, max } => {
                *value = (*value + direction)
                    .clamp(min.unwrap_or(isize::MIN), max.unwrap_or(isize::MAX));
            }
            FieldValue::Mood { value } => {
                *value =
                    Some(((value.unwrap_or_default() as isize + direction).clamp(0, 5)) as usize);
            }
            FieldValue::Optional(field_value, factory) => {
                if let Some(value) = field_value {
                    value.modify(direction);
                } else {
                    let factory = factory.as_ref();
                    let mut initial_value = factory();
                    initial_value.modify(direction);
                    *field_value = Some(Box::new(initial_value));
                }
            }
            FieldValue::Static(..) => {}
        }
    }

    fn modify_with(
        &mut self,
        field: Option<&toml::Value>,
        field_name: &str,
    ) -> color_eyre::Result<()> {
        match self {
            FieldValue::Optional(..) if field.is_none() => {}
            FieldValue::Mood { value } if field.is_none() => {
                *value = None;
            }
            _ if field.is_none() => {
                return Err(color_eyre::eyre::eyre!("Missing field: {}", field_name));
            }

            FieldValue::Bool(v) => {
                // Handled above
                let field = field.unwrap();
                let Some(stored_value) = field.as_bool() else {
                    return Err(color_eyre::eyre::eyre!(
                        "When parsing {}: Expected boolean, found {}",
                        field_name,
                        field.type_str()
                    ));
                };
                *v = stored_value;
            }
            FieldValue::Int { value, .. } => {
                // Handled above
                let field = field.unwrap();

                let Some(stored_value) = field.as_integer() else {
                    return Err(color_eyre::eyre::eyre!(
                        "When parsing {}: Expected integer, found {}",
                        field_name,
                        field.type_str()
                    ));
                };
                *value = stored_value as isize;
            }
            FieldValue::Mood { value } => {
                // Handled above
                let field = field.unwrap();

                let Some(stored_value) = field.as_integer() else {
                    return Err(color_eyre::eyre::eyre!(
                        "When parsing {}: Expected mood, found {}",
                        field_name,
                        field.type_str()
                    ));
                };
                *value = Some(stored_value as usize);
            }
            FieldValue::Optional(field_value, field_value_factory) => {
                if let Some(stored_value) = field_value {
                    stored_value.modify_with(field, field_name)?;
                } else {
                    let mut value = field_value_factory();
                    value.modify_with(field, field_name)?;
                    *field_value = Some(Box::new(value));
                }
            }
            FieldValue::Static(..) => {}
        }
        Ok(())
    }

    fn as_toml_value(&self) -> Option<toml::Value> {
        match self {
            FieldValue::Bool(v) => Some(toml::Value::Boolean(*v)),
            FieldValue::Int { value, .. } => Some(toml::Value::Integer(*value as i64)),
            FieldValue::Mood { value } => value.map(|v| toml::Value::Integer(v as i64)),
            FieldValue::Optional(field_value, ..) => {
                field_value.as_ref().and_then(|v| v.as_toml_value())
            }
            FieldValue::Static(value) => Some(toml::Value::String(value.clone())),
        }
    }
}

pub struct FieldMeta {
    pub id: &'static str,
    pub label: String,
    pub value: FieldValue,
}
impl FieldMeta {
    pub fn increment(&mut self) {
        self.modify(1);
    }
    pub fn decrement(&mut self) {
        self.modify(-1);
    }
    pub fn modify(&mut self, delta: isize) {
        self.value.modify(delta);
    }

    pub fn is_static(&self) -> bool {
        self.value.is_static()
    }
}
macro_rules! declare_fields {
    (
        $( $group_name:ident : [ $( $field:ident ),* ] ),*
    ) => {
        #[allow(unused)]
        pub struct Fields {
            $(
                $( pub $field: FieldMeta, )*
            )*
        }

        #[allow(unused)]
        impl Fields {
            const DEFINED_FIELDS: &'static [&'static str] = &[
                $(
                    $( stringify!($field), )*
                )*
            ];
            const DEFINED_GROUPS: &'static [&'static str] = &[
                $(
                    stringify!($group_name),
                )*
            ];
            const GROUPED_FIELDS: &'static [&'static [&'static str]] = &[
                $(
                    &[ $( stringify!($field), )* ],
                )*
            ];

            pub const LEN: usize = Self::DEFINED_FIELDS.len() - 1;

            pub fn groups(&self) -> Vec<(&'static str, Vec<&FieldMeta>)> {
                vec![
                    $(
                        (
                            stringify!($group_name),
                            vec![ $( &self.$field ),* ]
                        ),
                    )*
                ]
            }

            pub fn groups_mut(&mut self) -> Vec<(&'static str, Vec<&mut FieldMeta>)> {
                vec![
                    $(
                        (
                            stringify!($group_name),
                            vec![ $( &mut self.$field ),* ]
                        ),
                    )*
                ]
            }

            pub fn get(&self, field_name: &str) -> Option<&FieldMeta> {
                match field_name {
                    $( $( stringify!($field) => Some(&self.$field), )* )*
                    _ => None,
                }
            }

            pub fn get_mut(&mut self, field_name: &str) -> Option<&mut FieldMeta> {
                match field_name {
                    $( $( stringify!($field) => Some(&mut self.$field), )* )*
                    _ => None,
                }
            }

        }
    };
}

declare_fields!(
    day: [date],
    tasks: [teeth, shower],
    stats: [coffee, shit, sleep],
    mood: [early_morning, morning, afternoon, evening, night, late_night]
);

impl Default for Fields {
    fn default() -> Self {
        Self {
            date: FieldMeta {
                id: "static_date",
                label: "Date".to_string(),
                value: FieldValue::Static(Local::now().format("%Y-%m-%d").to_string()),
            },
            teeth: FieldMeta {
                id: "tasks_teeth",
                label: "Teeth".to_string(),
                value: FieldValue::Bool(false),
            },
            shower: FieldMeta {
                id: "tasks_shower",
                label: "Shower".to_string(),
                value: FieldValue::Bool(false),
            },
            coffee: FieldMeta {
                id: "stats_coffee",
                label: "Coffee".to_string(),
                value: FieldValue::Int {
                    value: 0,
                    min: Some(0),
                    max: None,
                },
            },
            shit: FieldMeta {
                id: "stats_shit",
                label: "Shit".to_string(),
                value: FieldValue::Int {
                    value: 0,
                    min: Some(0),
                    max: None,
                },
            },
            sleep: FieldMeta {
                id: "stats_sleep",
                label: "Sleep Hours".to_string(),
                value: FieldValue::Int {
                    value: 0,
                    min: Some(0),
                    max: Some(16),
                },
            },
            early_morning: FieldMeta {
                id: "mood_early_morning",
                label: "Early Morning".to_string(),
                value: FieldValue::Mood { value: None },
            },
            morning: FieldMeta {
                id: "mood_morning",
                label: "Morning".to_string(),
                value: FieldValue::Mood { value: None },
            },
            afternoon: FieldMeta {
                id: "mood_afternoon",
                label: "Afternoon".to_string(),
                value: FieldValue::Mood { value: None },
            },
            evening: FieldMeta {
                id: "mood_evening",
                label: "Evening".to_string(),
                value: FieldValue::Mood { value: None },
            },
            night: FieldMeta {
                id: "mood_night",
                label: "Night".to_string(),
                value: FieldValue::Mood { value: None },
            },
            late_night: FieldMeta {
                id: "mood_late_night",
                label: "Late Night".to_string(),
                value: FieldValue::Mood { value: None },
            },
        }
    }
}

impl Fields {
    fn file_path_now() -> color_eyre::Result<PathBuf> {
        let base_path =
            std::env::var("TRACKDIR")
                .map(PathBuf::from)
                .ok()
                .or(dirs::home_dir().map(|dir| dir.join(".days")))
                .unwrap_or(std::env::current_dir().expect(
                    "Ok what the fuck man you have nowhere to put shit not my fuckin problem, set TRACKDIR to a thing please",
                ));
        if !base_path.exists() {
            std::fs::create_dir_all(&base_path)?;
        } else if !base_path.is_dir() {
            return Err(color_eyre::eyre::eyre!("TRACKDIR is not a directory"));
        }

        let now = Local::now();
        let key = now.format("%Y-%m-%d").to_string();

        let mut filename = base_path.canonicalize()?.join(key);
        filename.set_extension("toml");

        Ok(filename)
    }

    pub fn load_or_create() -> color_eyre::Result<Self> {
        let filename = Self::file_path_now()?;

        if !filename.exists() {
            let this = Self::default();
            this.store()?;
            Ok(this)
        } else {
            let content = std::fs::read_to_string(&filename)?;
            Self::load(&content)
        }
    }

    // TODO: Convert these to actual ser/de impls
    pub fn load(content: &str) -> color_eyre::Result<Self> {
        let table = toml::from_str::<toml::Table>(content)?;
        let mut this = Self::default();

        for (group_name, field_names) in Self::DEFINED_GROUPS.into_iter().zip(Self::GROUPED_FIELDS)
        {
            let group = table
                .get(*group_name)
                .ok_or_else(|| color_eyre::eyre::eyre!("Missing group: {}", group_name))?;

            for field_name in field_names.iter() {
                let field = group.get(field_name);

                let Some(field_ref) = this.get_mut(field_name) else {
                    return Err(color_eyre::eyre::eyre!("Unknown field: {}", field_name));
                };

                field_ref.value.modify_with(field, field_name)?;
            }
        }

        Ok(this)
    }

    pub fn store(&self) -> color_eyre::Result<()> {
        let filename = Self::file_path_now()?;
        let mut table = toml::Table::new();

        for (group_name, field_names) in Self::DEFINED_GROUPS.into_iter().zip(Self::GROUPED_FIELDS)
        {
            let mut group = toml::Table::new();

            for field_name in field_names.iter() {
                let Some(field_ref) = self.get(field_name) else {
                    return Err(color_eyre::eyre::eyre!("Unknown field: {}", field_name));
                };

                if let Some(toml_value) = field_ref.value.as_toml_value() {
                    group.insert(field_name.to_string(), toml_value);
                }
            }

            table.insert(group_name.to_string(), toml::Value::Table(group));
        }

        let content = toml::to_string_pretty(&table)?;
        std::fs::write(&filename, content)?;
        Ok(())
    }
}

impl Fields {
    pub fn fields(&self) -> impl Iterator<Item = &FieldMeta> {
        self.groups()
            .into_iter()
            .map(|(_, fields)| fields)
            .flatten()
    }

    pub fn fields_mut(&mut self) -> impl Iterator<Item = &mut FieldMeta> {
        self.groups_mut()
            .into_iter()
            .map(|(_, fields)| fields)
            .flatten()
    }

    pub fn id_from_index(&self, index: usize) -> Option<&'static str> {
        Some(
            self.groups()
                .into_iter()
                .map(|(_, fields)| fields)
                .flatten()
                .nth(index)?
                .id,
        )
    }
}
