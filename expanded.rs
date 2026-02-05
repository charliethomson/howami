#![feature(prelude_import)]
#[macro_use]
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use ratatui::DefaultTerminal;
use crate::state::State;
mod schema {
    use std::path::PathBuf;
    use chrono::Local;
    use serde::{Deserialize, Serialize};
    pub struct TrackFile {
        pub day: TrackFileDay,
        pub tasks: TrackFileTasks,
        pub stats: TrackFileStats,
        pub mood: TrackFileMood,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TrackFile {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field4_finish(
                f,
                "TrackFile",
                "day",
                &self.day,
                "tasks",
                &self.tasks,
                "stats",
                &self.stats,
                "mood",
                &&self.mood,
            )
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for TrackFile {
        #[inline]
        fn clone(&self) -> TrackFile {
            TrackFile {
                day: ::core::clone::Clone::clone(&self.day),
                tasks: ::core::clone::Clone::clone(&self.tasks),
                stats: ::core::clone::Clone::clone(&self.stats),
                mood: ::core::clone::Clone::clone(&self.mood),
            }
        }
    }
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl _serde::Serialize for TrackFile {
            fn serialize<__S>(
                &self,
                __serializer: __S,
            ) -> _serde::__private228::Result<__S::Ok, __S::Error>
            where
                __S: _serde::Serializer,
            {
                let mut __serde_state = _serde::Serializer::serialize_struct(
                    __serializer,
                    "TrackFile",
                    false as usize + 1 + 1 + 1 + 1,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "day",
                    &self.day,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "tasks",
                    &self.tasks,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "stats",
                    &self.stats,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "mood",
                    &self.mood,
                )?;
                _serde::ser::SerializeStruct::end(__serde_state)
            }
        }
    };
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl<'de> _serde::Deserialize<'de> for TrackFile {
            fn deserialize<__D>(
                __deserializer: __D,
            ) -> _serde::__private228::Result<Self, __D::Error>
            where
                __D: _serde::Deserializer<'de>,
            {
                #[allow(non_camel_case_types)]
                #[doc(hidden)]
                enum __Field {
                    __field0,
                    __field1,
                    __field2,
                    __field3,
                    __ignore,
                }
                #[doc(hidden)]
                struct __FieldVisitor;
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                    type Value = __Field;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "field identifier",
                        )
                    }
                    fn visit_u64<__E>(
                        self,
                        __value: u64,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            0u64 => _serde::__private228::Ok(__Field::__field0),
                            1u64 => _serde::__private228::Ok(__Field::__field1),
                            2u64 => _serde::__private228::Ok(__Field::__field2),
                            3u64 => _serde::__private228::Ok(__Field::__field3),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_str<__E>(
                        self,
                        __value: &str,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            "day" => _serde::__private228::Ok(__Field::__field0),
                            "tasks" => _serde::__private228::Ok(__Field::__field1),
                            "stats" => _serde::__private228::Ok(__Field::__field2),
                            "mood" => _serde::__private228::Ok(__Field::__field3),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_bytes<__E>(
                        self,
                        __value: &[u8],
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            b"day" => _serde::__private228::Ok(__Field::__field0),
                            b"tasks" => _serde::__private228::Ok(__Field::__field1),
                            b"stats" => _serde::__private228::Ok(__Field::__field2),
                            b"mood" => _serde::__private228::Ok(__Field::__field3),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                }
                #[automatically_derived]
                impl<'de> _serde::Deserialize<'de> for __Field {
                    #[inline]
                    fn deserialize<__D>(
                        __deserializer: __D,
                    ) -> _serde::__private228::Result<Self, __D::Error>
                    where
                        __D: _serde::Deserializer<'de>,
                    {
                        _serde::Deserializer::deserialize_identifier(
                            __deserializer,
                            __FieldVisitor,
                        )
                    }
                }
                #[doc(hidden)]
                struct __Visitor<'de> {
                    marker: _serde::__private228::PhantomData<TrackFile>,
                    lifetime: _serde::__private228::PhantomData<&'de ()>,
                }
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                    type Value = TrackFile;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "struct TrackFile",
                        )
                    }
                    #[inline]
                    fn visit_seq<__A>(
                        self,
                        mut __seq: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::SeqAccess<'de>,
                    {
                        let __field0 = match _serde::de::SeqAccess::next_element::<
                            TrackFileDay,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        0usize,
                                        &"struct TrackFile with 4 elements",
                                    ),
                                );
                            }
                        };
                        let __field1 = match _serde::de::SeqAccess::next_element::<
                            TrackFileTasks,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        1usize,
                                        &"struct TrackFile with 4 elements",
                                    ),
                                );
                            }
                        };
                        let __field2 = match _serde::de::SeqAccess::next_element::<
                            TrackFileStats,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        2usize,
                                        &"struct TrackFile with 4 elements",
                                    ),
                                );
                            }
                        };
                        let __field3 = match _serde::de::SeqAccess::next_element::<
                            TrackFileMood,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        3usize,
                                        &"struct TrackFile with 4 elements",
                                    ),
                                );
                            }
                        };
                        _serde::__private228::Ok(TrackFile {
                            day: __field0,
                            tasks: __field1,
                            stats: __field2,
                            mood: __field3,
                        })
                    }
                    #[inline]
                    fn visit_map<__A>(
                        self,
                        mut __map: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::MapAccess<'de>,
                    {
                        let mut __field0: _serde::__private228::Option<TrackFileDay> = _serde::__private228::None;
                        let mut __field1: _serde::__private228::Option<TrackFileTasks> = _serde::__private228::None;
                        let mut __field2: _serde::__private228::Option<TrackFileStats> = _serde::__private228::None;
                        let mut __field3: _serde::__private228::Option<TrackFileMood> = _serde::__private228::None;
                        while let _serde::__private228::Some(__key) = _serde::de::MapAccess::next_key::<
                            __Field,
                        >(&mut __map)? {
                            match __key {
                                __Field::__field0 => {
                                    if _serde::__private228::Option::is_some(&__field0) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("day"),
                                        );
                                    }
                                    __field0 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            TrackFileDay,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field1 => {
                                    if _serde::__private228::Option::is_some(&__field1) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("tasks"),
                                        );
                                    }
                                    __field1 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            TrackFileTasks,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field2 => {
                                    if _serde::__private228::Option::is_some(&__field2) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("stats"),
                                        );
                                    }
                                    __field2 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            TrackFileStats,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field3 => {
                                    if _serde::__private228::Option::is_some(&__field3) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("mood"),
                                        );
                                    }
                                    __field3 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            TrackFileMood,
                                        >(&mut __map)?,
                                    );
                                }
                                _ => {
                                    let _ = _serde::de::MapAccess::next_value::<
                                        _serde::de::IgnoredAny,
                                    >(&mut __map)?;
                                }
                            }
                        }
                        let __field0 = match __field0 {
                            _serde::__private228::Some(__field0) => __field0,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("day")?
                            }
                        };
                        let __field1 = match __field1 {
                            _serde::__private228::Some(__field1) => __field1,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("tasks")?
                            }
                        };
                        let __field2 = match __field2 {
                            _serde::__private228::Some(__field2) => __field2,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("stats")?
                            }
                        };
                        let __field3 = match __field3 {
                            _serde::__private228::Some(__field3) => __field3,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("mood")?
                            }
                        };
                        _serde::__private228::Ok(TrackFile {
                            day: __field0,
                            tasks: __field1,
                            stats: __field2,
                            mood: __field3,
                        })
                    }
                }
                #[doc(hidden)]
                const FIELDS: &'static [&'static str] = &[
                    "day",
                    "tasks",
                    "stats",
                    "mood",
                ];
                _serde::Deserializer::deserialize_struct(
                    __deserializer,
                    "TrackFile",
                    FIELDS,
                    __Visitor {
                        marker: _serde::__private228::PhantomData::<TrackFile>,
                        lifetime: _serde::__private228::PhantomData,
                    },
                )
            }
        }
    };
    impl TrackFile {
        fn file_path_now() -> color_eyre::Result<PathBuf> {
            let base_path = PathBuf::from(
                std::env::var("TRACKDIR").unwrap_or("~/.days".into()),
            );
            if !base_path.exists() {
                std::fs::create_dir_all(&base_path)?;
            } else if !base_path.is_dir() {
                return Err({
                    let error = ::eyre::private::format_err(
                        format_args!("TRACKDIR is not a directory"),
                    );
                    error
                });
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
                let this = toml::from_str(&content)?;
                Ok(this)
            }
        }
        pub fn store(&self) -> color_eyre::Result<()> {
            let filename = Self::file_path_now()?;
            let content = toml::to_string(&self)?;
            std::fs::write(&filename, content)?;
            Ok(())
        }
    }
    impl Default for TrackFile {
        fn default() -> Self {
            Self {
                day: TrackFileDay {
                    date: Local::now().date_naive(),
                },
                tasks: TrackFileTasks {
                    teeth: false,
                    shower: false,
                },
                stats: TrackFileStats {
                    coffee: 0,
                    shit: 0,
                    sleep_hours: None,
                },
                mood: TrackFileMood {
                    early_morning: None,
                    morning: None,
                    afternoon: None,
                    evening: None,
                    night: None,
                    late_night: None,
                },
            }
        }
    }
    pub struct TrackFileDay {
        pub date: chrono::NaiveDate,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TrackFileDay {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field1_finish(
                f,
                "TrackFileDay",
                "date",
                &&self.date,
            )
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for TrackFileDay {
        #[inline]
        fn clone(&self) -> TrackFileDay {
            TrackFileDay {
                date: ::core::clone::Clone::clone(&self.date),
            }
        }
    }
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl _serde::Serialize for TrackFileDay {
            fn serialize<__S>(
                &self,
                __serializer: __S,
            ) -> _serde::__private228::Result<__S::Ok, __S::Error>
            where
                __S: _serde::Serializer,
            {
                let mut __serde_state = _serde::Serializer::serialize_struct(
                    __serializer,
                    "TrackFileDay",
                    false as usize + 1,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "date",
                    &self.date,
                )?;
                _serde::ser::SerializeStruct::end(__serde_state)
            }
        }
    };
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl<'de> _serde::Deserialize<'de> for TrackFileDay {
            fn deserialize<__D>(
                __deserializer: __D,
            ) -> _serde::__private228::Result<Self, __D::Error>
            where
                __D: _serde::Deserializer<'de>,
            {
                #[allow(non_camel_case_types)]
                #[doc(hidden)]
                enum __Field {
                    __field0,
                    __ignore,
                }
                #[doc(hidden)]
                struct __FieldVisitor;
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                    type Value = __Field;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "field identifier",
                        )
                    }
                    fn visit_u64<__E>(
                        self,
                        __value: u64,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            0u64 => _serde::__private228::Ok(__Field::__field0),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_str<__E>(
                        self,
                        __value: &str,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            "date" => _serde::__private228::Ok(__Field::__field0),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_bytes<__E>(
                        self,
                        __value: &[u8],
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            b"date" => _serde::__private228::Ok(__Field::__field0),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                }
                #[automatically_derived]
                impl<'de> _serde::Deserialize<'de> for __Field {
                    #[inline]
                    fn deserialize<__D>(
                        __deserializer: __D,
                    ) -> _serde::__private228::Result<Self, __D::Error>
                    where
                        __D: _serde::Deserializer<'de>,
                    {
                        _serde::Deserializer::deserialize_identifier(
                            __deserializer,
                            __FieldVisitor,
                        )
                    }
                }
                #[doc(hidden)]
                struct __Visitor<'de> {
                    marker: _serde::__private228::PhantomData<TrackFileDay>,
                    lifetime: _serde::__private228::PhantomData<&'de ()>,
                }
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                    type Value = TrackFileDay;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "struct TrackFileDay",
                        )
                    }
                    #[inline]
                    fn visit_seq<__A>(
                        self,
                        mut __seq: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::SeqAccess<'de>,
                    {
                        let __field0 = match _serde::de::SeqAccess::next_element::<
                            chrono::NaiveDate,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        0usize,
                                        &"struct TrackFileDay with 1 element",
                                    ),
                                );
                            }
                        };
                        _serde::__private228::Ok(TrackFileDay { date: __field0 })
                    }
                    #[inline]
                    fn visit_map<__A>(
                        self,
                        mut __map: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::MapAccess<'de>,
                    {
                        let mut __field0: _serde::__private228::Option<
                            chrono::NaiveDate,
                        > = _serde::__private228::None;
                        while let _serde::__private228::Some(__key) = _serde::de::MapAccess::next_key::<
                            __Field,
                        >(&mut __map)? {
                            match __key {
                                __Field::__field0 => {
                                    if _serde::__private228::Option::is_some(&__field0) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("date"),
                                        );
                                    }
                                    __field0 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            chrono::NaiveDate,
                                        >(&mut __map)?,
                                    );
                                }
                                _ => {
                                    let _ = _serde::de::MapAccess::next_value::<
                                        _serde::de::IgnoredAny,
                                    >(&mut __map)?;
                                }
                            }
                        }
                        let __field0 = match __field0 {
                            _serde::__private228::Some(__field0) => __field0,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("date")?
                            }
                        };
                        _serde::__private228::Ok(TrackFileDay { date: __field0 })
                    }
                }
                #[doc(hidden)]
                const FIELDS: &'static [&'static str] = &["date"];
                _serde::Deserializer::deserialize_struct(
                    __deserializer,
                    "TrackFileDay",
                    FIELDS,
                    __Visitor {
                        marker: _serde::__private228::PhantomData::<TrackFileDay>,
                        lifetime: _serde::__private228::PhantomData,
                    },
                )
            }
        }
    };
    pub struct TrackFileTasks {
        pub teeth: bool,
        pub shower: bool,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TrackFileTasks {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "TrackFileTasks",
                "teeth",
                &self.teeth,
                "shower",
                &&self.shower,
            )
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for TrackFileTasks {
        #[inline]
        fn clone(&self) -> TrackFileTasks {
            TrackFileTasks {
                teeth: ::core::clone::Clone::clone(&self.teeth),
                shower: ::core::clone::Clone::clone(&self.shower),
            }
        }
    }
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl _serde::Serialize for TrackFileTasks {
            fn serialize<__S>(
                &self,
                __serializer: __S,
            ) -> _serde::__private228::Result<__S::Ok, __S::Error>
            where
                __S: _serde::Serializer,
            {
                let mut __serde_state = _serde::Serializer::serialize_struct(
                    __serializer,
                    "TrackFileTasks",
                    false as usize + 1 + 1,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "teeth",
                    &self.teeth,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "shower",
                    &self.shower,
                )?;
                _serde::ser::SerializeStruct::end(__serde_state)
            }
        }
    };
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl<'de> _serde::Deserialize<'de> for TrackFileTasks {
            fn deserialize<__D>(
                __deserializer: __D,
            ) -> _serde::__private228::Result<Self, __D::Error>
            where
                __D: _serde::Deserializer<'de>,
            {
                #[allow(non_camel_case_types)]
                #[doc(hidden)]
                enum __Field {
                    __field0,
                    __field1,
                    __ignore,
                }
                #[doc(hidden)]
                struct __FieldVisitor;
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                    type Value = __Field;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "field identifier",
                        )
                    }
                    fn visit_u64<__E>(
                        self,
                        __value: u64,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            0u64 => _serde::__private228::Ok(__Field::__field0),
                            1u64 => _serde::__private228::Ok(__Field::__field1),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_str<__E>(
                        self,
                        __value: &str,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            "teeth" => _serde::__private228::Ok(__Field::__field0),
                            "shower" => _serde::__private228::Ok(__Field::__field1),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_bytes<__E>(
                        self,
                        __value: &[u8],
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            b"teeth" => _serde::__private228::Ok(__Field::__field0),
                            b"shower" => _serde::__private228::Ok(__Field::__field1),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                }
                #[automatically_derived]
                impl<'de> _serde::Deserialize<'de> for __Field {
                    #[inline]
                    fn deserialize<__D>(
                        __deserializer: __D,
                    ) -> _serde::__private228::Result<Self, __D::Error>
                    where
                        __D: _serde::Deserializer<'de>,
                    {
                        _serde::Deserializer::deserialize_identifier(
                            __deserializer,
                            __FieldVisitor,
                        )
                    }
                }
                #[doc(hidden)]
                struct __Visitor<'de> {
                    marker: _serde::__private228::PhantomData<TrackFileTasks>,
                    lifetime: _serde::__private228::PhantomData<&'de ()>,
                }
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                    type Value = TrackFileTasks;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "struct TrackFileTasks",
                        )
                    }
                    #[inline]
                    fn visit_seq<__A>(
                        self,
                        mut __seq: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::SeqAccess<'de>,
                    {
                        let __field0 = match _serde::de::SeqAccess::next_element::<
                            bool,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        0usize,
                                        &"struct TrackFileTasks with 2 elements",
                                    ),
                                );
                            }
                        };
                        let __field1 = match _serde::de::SeqAccess::next_element::<
                            bool,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        1usize,
                                        &"struct TrackFileTasks with 2 elements",
                                    ),
                                );
                            }
                        };
                        _serde::__private228::Ok(TrackFileTasks {
                            teeth: __field0,
                            shower: __field1,
                        })
                    }
                    #[inline]
                    fn visit_map<__A>(
                        self,
                        mut __map: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::MapAccess<'de>,
                    {
                        let mut __field0: _serde::__private228::Option<bool> = _serde::__private228::None;
                        let mut __field1: _serde::__private228::Option<bool> = _serde::__private228::None;
                        while let _serde::__private228::Some(__key) = _serde::de::MapAccess::next_key::<
                            __Field,
                        >(&mut __map)? {
                            match __key {
                                __Field::__field0 => {
                                    if _serde::__private228::Option::is_some(&__field0) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("teeth"),
                                        );
                                    }
                                    __field0 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<bool>(&mut __map)?,
                                    );
                                }
                                __Field::__field1 => {
                                    if _serde::__private228::Option::is_some(&__field1) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("shower"),
                                        );
                                    }
                                    __field1 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<bool>(&mut __map)?,
                                    );
                                }
                                _ => {
                                    let _ = _serde::de::MapAccess::next_value::<
                                        _serde::de::IgnoredAny,
                                    >(&mut __map)?;
                                }
                            }
                        }
                        let __field0 = match __field0 {
                            _serde::__private228::Some(__field0) => __field0,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("teeth")?
                            }
                        };
                        let __field1 = match __field1 {
                            _serde::__private228::Some(__field1) => __field1,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("shower")?
                            }
                        };
                        _serde::__private228::Ok(TrackFileTasks {
                            teeth: __field0,
                            shower: __field1,
                        })
                    }
                }
                #[doc(hidden)]
                const FIELDS: &'static [&'static str] = &["teeth", "shower"];
                _serde::Deserializer::deserialize_struct(
                    __deserializer,
                    "TrackFileTasks",
                    FIELDS,
                    __Visitor {
                        marker: _serde::__private228::PhantomData::<TrackFileTasks>,
                        lifetime: _serde::__private228::PhantomData,
                    },
                )
            }
        }
    };
    pub struct TrackFileStats {
        pub coffee: usize,
        pub shit: usize,
        pub sleep_hours: Option<usize>,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TrackFileStats {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(
                f,
                "TrackFileStats",
                "coffee",
                &self.coffee,
                "shit",
                &self.shit,
                "sleep_hours",
                &&self.sleep_hours,
            )
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for TrackFileStats {
        #[inline]
        fn clone(&self) -> TrackFileStats {
            TrackFileStats {
                coffee: ::core::clone::Clone::clone(&self.coffee),
                shit: ::core::clone::Clone::clone(&self.shit),
                sleep_hours: ::core::clone::Clone::clone(&self.sleep_hours),
            }
        }
    }
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl _serde::Serialize for TrackFileStats {
            fn serialize<__S>(
                &self,
                __serializer: __S,
            ) -> _serde::__private228::Result<__S::Ok, __S::Error>
            where
                __S: _serde::Serializer,
            {
                let mut __serde_state = _serde::Serializer::serialize_struct(
                    __serializer,
                    "TrackFileStats",
                    false as usize + 1 + 1 + 1,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "coffee",
                    &self.coffee,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "shit",
                    &self.shit,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "sleep_hours",
                    &self.sleep_hours,
                )?;
                _serde::ser::SerializeStruct::end(__serde_state)
            }
        }
    };
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl<'de> _serde::Deserialize<'de> for TrackFileStats {
            fn deserialize<__D>(
                __deserializer: __D,
            ) -> _serde::__private228::Result<Self, __D::Error>
            where
                __D: _serde::Deserializer<'de>,
            {
                #[allow(non_camel_case_types)]
                #[doc(hidden)]
                enum __Field {
                    __field0,
                    __field1,
                    __field2,
                    __ignore,
                }
                #[doc(hidden)]
                struct __FieldVisitor;
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                    type Value = __Field;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "field identifier",
                        )
                    }
                    fn visit_u64<__E>(
                        self,
                        __value: u64,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            0u64 => _serde::__private228::Ok(__Field::__field0),
                            1u64 => _serde::__private228::Ok(__Field::__field1),
                            2u64 => _serde::__private228::Ok(__Field::__field2),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_str<__E>(
                        self,
                        __value: &str,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            "coffee" => _serde::__private228::Ok(__Field::__field0),
                            "shit" => _serde::__private228::Ok(__Field::__field1),
                            "sleep_hours" => _serde::__private228::Ok(__Field::__field2),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_bytes<__E>(
                        self,
                        __value: &[u8],
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            b"coffee" => _serde::__private228::Ok(__Field::__field0),
                            b"shit" => _serde::__private228::Ok(__Field::__field1),
                            b"sleep_hours" => _serde::__private228::Ok(__Field::__field2),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                }
                #[automatically_derived]
                impl<'de> _serde::Deserialize<'de> for __Field {
                    #[inline]
                    fn deserialize<__D>(
                        __deserializer: __D,
                    ) -> _serde::__private228::Result<Self, __D::Error>
                    where
                        __D: _serde::Deserializer<'de>,
                    {
                        _serde::Deserializer::deserialize_identifier(
                            __deserializer,
                            __FieldVisitor,
                        )
                    }
                }
                #[doc(hidden)]
                struct __Visitor<'de> {
                    marker: _serde::__private228::PhantomData<TrackFileStats>,
                    lifetime: _serde::__private228::PhantomData<&'de ()>,
                }
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                    type Value = TrackFileStats;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "struct TrackFileStats",
                        )
                    }
                    #[inline]
                    fn visit_seq<__A>(
                        self,
                        mut __seq: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::SeqAccess<'de>,
                    {
                        let __field0 = match _serde::de::SeqAccess::next_element::<
                            usize,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        0usize,
                                        &"struct TrackFileStats with 3 elements",
                                    ),
                                );
                            }
                        };
                        let __field1 = match _serde::de::SeqAccess::next_element::<
                            usize,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        1usize,
                                        &"struct TrackFileStats with 3 elements",
                                    ),
                                );
                            }
                        };
                        let __field2 = match _serde::de::SeqAccess::next_element::<
                            Option<usize>,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        2usize,
                                        &"struct TrackFileStats with 3 elements",
                                    ),
                                );
                            }
                        };
                        _serde::__private228::Ok(TrackFileStats {
                            coffee: __field0,
                            shit: __field1,
                            sleep_hours: __field2,
                        })
                    }
                    #[inline]
                    fn visit_map<__A>(
                        self,
                        mut __map: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::MapAccess<'de>,
                    {
                        let mut __field0: _serde::__private228::Option<usize> = _serde::__private228::None;
                        let mut __field1: _serde::__private228::Option<usize> = _serde::__private228::None;
                        let mut __field2: _serde::__private228::Option<Option<usize>> = _serde::__private228::None;
                        while let _serde::__private228::Some(__key) = _serde::de::MapAccess::next_key::<
                            __Field,
                        >(&mut __map)? {
                            match __key {
                                __Field::__field0 => {
                                    if _serde::__private228::Option::is_some(&__field0) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("coffee"),
                                        );
                                    }
                                    __field0 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<usize>(&mut __map)?,
                                    );
                                }
                                __Field::__field1 => {
                                    if _serde::__private228::Option::is_some(&__field1) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("shit"),
                                        );
                                    }
                                    __field1 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<usize>(&mut __map)?,
                                    );
                                }
                                __Field::__field2 => {
                                    if _serde::__private228::Option::is_some(&__field2) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field(
                                                "sleep_hours",
                                            ),
                                        );
                                    }
                                    __field2 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            Option<usize>,
                                        >(&mut __map)?,
                                    );
                                }
                                _ => {
                                    let _ = _serde::de::MapAccess::next_value::<
                                        _serde::de::IgnoredAny,
                                    >(&mut __map)?;
                                }
                            }
                        }
                        let __field0 = match __field0 {
                            _serde::__private228::Some(__field0) => __field0,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("coffee")?
                            }
                        };
                        let __field1 = match __field1 {
                            _serde::__private228::Some(__field1) => __field1,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("shit")?
                            }
                        };
                        let __field2 = match __field2 {
                            _serde::__private228::Some(__field2) => __field2,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("sleep_hours")?
                            }
                        };
                        _serde::__private228::Ok(TrackFileStats {
                            coffee: __field0,
                            shit: __field1,
                            sleep_hours: __field2,
                        })
                    }
                }
                #[doc(hidden)]
                const FIELDS: &'static [&'static str] = &[
                    "coffee",
                    "shit",
                    "sleep_hours",
                ];
                _serde::Deserializer::deserialize_struct(
                    __deserializer,
                    "TrackFileStats",
                    FIELDS,
                    __Visitor {
                        marker: _serde::__private228::PhantomData::<TrackFileStats>,
                        lifetime: _serde::__private228::PhantomData,
                    },
                )
            }
        }
    };
    pub struct TrackFileMood {
        pub early_morning: Option<usize>,
        pub morning: Option<usize>,
        pub afternoon: Option<usize>,
        pub evening: Option<usize>,
        pub night: Option<usize>,
        pub late_night: Option<usize>,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TrackFileMood {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            let names: &'static _ = &[
                "early_morning",
                "morning",
                "afternoon",
                "evening",
                "night",
                "late_night",
            ];
            let values: &[&dyn ::core::fmt::Debug] = &[
                &self.early_morning,
                &self.morning,
                &self.afternoon,
                &self.evening,
                &self.night,
                &&self.late_night,
            ];
            ::core::fmt::Formatter::debug_struct_fields_finish(
                f,
                "TrackFileMood",
                names,
                values,
            )
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for TrackFileMood {
        #[inline]
        fn clone(&self) -> TrackFileMood {
            TrackFileMood {
                early_morning: ::core::clone::Clone::clone(&self.early_morning),
                morning: ::core::clone::Clone::clone(&self.morning),
                afternoon: ::core::clone::Clone::clone(&self.afternoon),
                evening: ::core::clone::Clone::clone(&self.evening),
                night: ::core::clone::Clone::clone(&self.night),
                late_night: ::core::clone::Clone::clone(&self.late_night),
            }
        }
    }
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl _serde::Serialize for TrackFileMood {
            fn serialize<__S>(
                &self,
                __serializer: __S,
            ) -> _serde::__private228::Result<__S::Ok, __S::Error>
            where
                __S: _serde::Serializer,
            {
                let mut __serde_state = _serde::Serializer::serialize_struct(
                    __serializer,
                    "TrackFileMood",
                    false as usize + 1 + 1 + 1 + 1 + 1 + 1,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "early_morning",
                    &self.early_morning,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "morning",
                    &self.morning,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "afternoon",
                    &self.afternoon,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "evening",
                    &self.evening,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "night",
                    &self.night,
                )?;
                _serde::ser::SerializeStruct::serialize_field(
                    &mut __serde_state,
                    "late_night",
                    &self.late_night,
                )?;
                _serde::ser::SerializeStruct::end(__serde_state)
            }
        }
    };
    #[doc(hidden)]
    #[allow(
        non_upper_case_globals,
        unused_attributes,
        unused_qualifications,
        clippy::absolute_paths,
    )]
    const _: () = {
        #[allow(unused_extern_crates, clippy::useless_attribute)]
        extern crate serde as _serde;
        #[automatically_derived]
        impl<'de> _serde::Deserialize<'de> for TrackFileMood {
            fn deserialize<__D>(
                __deserializer: __D,
            ) -> _serde::__private228::Result<Self, __D::Error>
            where
                __D: _serde::Deserializer<'de>,
            {
                #[allow(non_camel_case_types)]
                #[doc(hidden)]
                enum __Field {
                    __field0,
                    __field1,
                    __field2,
                    __field3,
                    __field4,
                    __field5,
                    __ignore,
                }
                #[doc(hidden)]
                struct __FieldVisitor;
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                    type Value = __Field;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "field identifier",
                        )
                    }
                    fn visit_u64<__E>(
                        self,
                        __value: u64,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            0u64 => _serde::__private228::Ok(__Field::__field0),
                            1u64 => _serde::__private228::Ok(__Field::__field1),
                            2u64 => _serde::__private228::Ok(__Field::__field2),
                            3u64 => _serde::__private228::Ok(__Field::__field3),
                            4u64 => _serde::__private228::Ok(__Field::__field4),
                            5u64 => _serde::__private228::Ok(__Field::__field5),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_str<__E>(
                        self,
                        __value: &str,
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            "early_morning" => {
                                _serde::__private228::Ok(__Field::__field0)
                            }
                            "morning" => _serde::__private228::Ok(__Field::__field1),
                            "afternoon" => _serde::__private228::Ok(__Field::__field2),
                            "evening" => _serde::__private228::Ok(__Field::__field3),
                            "night" => _serde::__private228::Ok(__Field::__field4),
                            "late_night" => _serde::__private228::Ok(__Field::__field5),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                    fn visit_bytes<__E>(
                        self,
                        __value: &[u8],
                    ) -> _serde::__private228::Result<Self::Value, __E>
                    where
                        __E: _serde::de::Error,
                    {
                        match __value {
                            b"early_morning" => {
                                _serde::__private228::Ok(__Field::__field0)
                            }
                            b"morning" => _serde::__private228::Ok(__Field::__field1),
                            b"afternoon" => _serde::__private228::Ok(__Field::__field2),
                            b"evening" => _serde::__private228::Ok(__Field::__field3),
                            b"night" => _serde::__private228::Ok(__Field::__field4),
                            b"late_night" => _serde::__private228::Ok(__Field::__field5),
                            _ => _serde::__private228::Ok(__Field::__ignore),
                        }
                    }
                }
                #[automatically_derived]
                impl<'de> _serde::Deserialize<'de> for __Field {
                    #[inline]
                    fn deserialize<__D>(
                        __deserializer: __D,
                    ) -> _serde::__private228::Result<Self, __D::Error>
                    where
                        __D: _serde::Deserializer<'de>,
                    {
                        _serde::Deserializer::deserialize_identifier(
                            __deserializer,
                            __FieldVisitor,
                        )
                    }
                }
                #[doc(hidden)]
                struct __Visitor<'de> {
                    marker: _serde::__private228::PhantomData<TrackFileMood>,
                    lifetime: _serde::__private228::PhantomData<&'de ()>,
                }
                #[automatically_derived]
                impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                    type Value = TrackFileMood;
                    fn expecting(
                        &self,
                        __formatter: &mut _serde::__private228::Formatter,
                    ) -> _serde::__private228::fmt::Result {
                        _serde::__private228::Formatter::write_str(
                            __formatter,
                            "struct TrackFileMood",
                        )
                    }
                    #[inline]
                    fn visit_seq<__A>(
                        self,
                        mut __seq: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::SeqAccess<'de>,
                    {
                        let __field0 = match _serde::de::SeqAccess::next_element::<
                            Option<usize>,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        0usize,
                                        &"struct TrackFileMood with 6 elements",
                                    ),
                                );
                            }
                        };
                        let __field1 = match _serde::de::SeqAccess::next_element::<
                            Option<usize>,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        1usize,
                                        &"struct TrackFileMood with 6 elements",
                                    ),
                                );
                            }
                        };
                        let __field2 = match _serde::de::SeqAccess::next_element::<
                            Option<usize>,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        2usize,
                                        &"struct TrackFileMood with 6 elements",
                                    ),
                                );
                            }
                        };
                        let __field3 = match _serde::de::SeqAccess::next_element::<
                            Option<usize>,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        3usize,
                                        &"struct TrackFileMood with 6 elements",
                                    ),
                                );
                            }
                        };
                        let __field4 = match _serde::de::SeqAccess::next_element::<
                            Option<usize>,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        4usize,
                                        &"struct TrackFileMood with 6 elements",
                                    ),
                                );
                            }
                        };
                        let __field5 = match _serde::de::SeqAccess::next_element::<
                            Option<usize>,
                        >(&mut __seq)? {
                            _serde::__private228::Some(__value) => __value,
                            _serde::__private228::None => {
                                return _serde::__private228::Err(
                                    _serde::de::Error::invalid_length(
                                        5usize,
                                        &"struct TrackFileMood with 6 elements",
                                    ),
                                );
                            }
                        };
                        _serde::__private228::Ok(TrackFileMood {
                            early_morning: __field0,
                            morning: __field1,
                            afternoon: __field2,
                            evening: __field3,
                            night: __field4,
                            late_night: __field5,
                        })
                    }
                    #[inline]
                    fn visit_map<__A>(
                        self,
                        mut __map: __A,
                    ) -> _serde::__private228::Result<Self::Value, __A::Error>
                    where
                        __A: _serde::de::MapAccess<'de>,
                    {
                        let mut __field0: _serde::__private228::Option<Option<usize>> = _serde::__private228::None;
                        let mut __field1: _serde::__private228::Option<Option<usize>> = _serde::__private228::None;
                        let mut __field2: _serde::__private228::Option<Option<usize>> = _serde::__private228::None;
                        let mut __field3: _serde::__private228::Option<Option<usize>> = _serde::__private228::None;
                        let mut __field4: _serde::__private228::Option<Option<usize>> = _serde::__private228::None;
                        let mut __field5: _serde::__private228::Option<Option<usize>> = _serde::__private228::None;
                        while let _serde::__private228::Some(__key) = _serde::de::MapAccess::next_key::<
                            __Field,
                        >(&mut __map)? {
                            match __key {
                                __Field::__field0 => {
                                    if _serde::__private228::Option::is_some(&__field0) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field(
                                                "early_morning",
                                            ),
                                        );
                                    }
                                    __field0 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            Option<usize>,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field1 => {
                                    if _serde::__private228::Option::is_some(&__field1) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field(
                                                "morning",
                                            ),
                                        );
                                    }
                                    __field1 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            Option<usize>,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field2 => {
                                    if _serde::__private228::Option::is_some(&__field2) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field(
                                                "afternoon",
                                            ),
                                        );
                                    }
                                    __field2 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            Option<usize>,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field3 => {
                                    if _serde::__private228::Option::is_some(&__field3) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field(
                                                "evening",
                                            ),
                                        );
                                    }
                                    __field3 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            Option<usize>,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field4 => {
                                    if _serde::__private228::Option::is_some(&__field4) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field("night"),
                                        );
                                    }
                                    __field4 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            Option<usize>,
                                        >(&mut __map)?,
                                    );
                                }
                                __Field::__field5 => {
                                    if _serde::__private228::Option::is_some(&__field5) {
                                        return _serde::__private228::Err(
                                            <__A::Error as _serde::de::Error>::duplicate_field(
                                                "late_night",
                                            ),
                                        );
                                    }
                                    __field5 = _serde::__private228::Some(
                                        _serde::de::MapAccess::next_value::<
                                            Option<usize>,
                                        >(&mut __map)?,
                                    );
                                }
                                _ => {
                                    let _ = _serde::de::MapAccess::next_value::<
                                        _serde::de::IgnoredAny,
                                    >(&mut __map)?;
                                }
                            }
                        }
                        let __field0 = match __field0 {
                            _serde::__private228::Some(__field0) => __field0,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("early_morning")?
                            }
                        };
                        let __field1 = match __field1 {
                            _serde::__private228::Some(__field1) => __field1,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("morning")?
                            }
                        };
                        let __field2 = match __field2 {
                            _serde::__private228::Some(__field2) => __field2,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("afternoon")?
                            }
                        };
                        let __field3 = match __field3 {
                            _serde::__private228::Some(__field3) => __field3,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("evening")?
                            }
                        };
                        let __field4 = match __field4 {
                            _serde::__private228::Some(__field4) => __field4,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("night")?
                            }
                        };
                        let __field5 = match __field5 {
                            _serde::__private228::Some(__field5) => __field5,
                            _serde::__private228::None => {
                                _serde::__private228::de::missing_field("late_night")?
                            }
                        };
                        _serde::__private228::Ok(TrackFileMood {
                            early_morning: __field0,
                            morning: __field1,
                            afternoon: __field2,
                            evening: __field3,
                            night: __field4,
                            late_night: __field5,
                        })
                    }
                }
                #[doc(hidden)]
                const FIELDS: &'static [&'static str] = &[
                    "early_morning",
                    "morning",
                    "afternoon",
                    "evening",
                    "night",
                    "late_night",
                ];
                _serde::Deserializer::deserialize_struct(
                    __deserializer,
                    "TrackFileMood",
                    FIELDS,
                    __Visitor {
                        marker: _serde::__private228::PhantomData::<TrackFileMood>,
                        lifetime: _serde::__private228::PhantomData,
                    },
                )
            }
        }
    };
}
mod state {
    use std::time::Duration;
    use crossterm::event::{Event, KeyCode};
    use ratatui::{prelude::*, widgets::{Block, Paragraph}};
    use crate::schema::TrackFile;
    struct FieldMeta {
        id: &'static str,
        label: String,
        value: FieldValue,
    }
    pub struct Fields {
        pub teeth: FieldMeta,
        pub shower: FieldMeta,
        pub coffee: FieldMeta,
        pub shit: FieldMeta,
        pub sleep: FieldMeta,
        pub early_morning: FieldMeta,
        pub morning: FieldMeta,
        pub afternoon: FieldMeta,
        pub evening: FieldMeta,
        pub night: FieldMeta,
        pub late_night: FieldMeta,
    }
    impl Fields {
        const _DefinedFields: [&'static str; _] = [
            "teeth",
            "shower",
            "coffee",
            "shit",
            "sleep",
            "early_morning",
            "morning",
            "afternoon",
            "evening",
            "night",
            "late_night",
        ];
        pub const LEN: usize = Self::_DefinedFields.len();
        pub fn groups(&self) -> Vec<(&'static str, Vec<&FieldMeta>)> {
            <[_]>::into_vec(
                ::alloc::boxed::box_new([
                    (
                        "tasks",
                        <[_]>::into_vec(
                            ::alloc::boxed::box_new([&self.teeth, &self.shower]),
                        ),
                    ),
                    (
                        "stats",
                        <[_]>::into_vec(
                            ::alloc::boxed::box_new([
                                &self.coffee,
                                &self.shit,
                                &self.sleep,
                            ]),
                        ),
                    ),
                    (
                        "mood",
                        <[_]>::into_vec(
                            ::alloc::boxed::box_new([
                                &self.early_morning,
                                &self.morning,
                                &self.afternoon,
                                &self.evening,
                                &self.night,
                                &self.late_night,
                            ]),
                        ),
                    ),
                ]),
            )
        }
        pub fn groups_mut(&mut self) -> Vec<(&'static str, Vec<&mut FieldMeta>)> {
            <[_]>::into_vec(
                ::alloc::boxed::box_new([
                    (
                        "tasks",
                        <[_]>::into_vec(
                            ::alloc::boxed::box_new([&mut self.teeth, &mut self.shower]),
                        ),
                    ),
                    (
                        "stats",
                        <[_]>::into_vec(
                            ::alloc::boxed::box_new([
                                &mut self.coffee,
                                &mut self.shit,
                                &mut self.sleep,
                            ]),
                        ),
                    ),
                    (
                        "mood",
                        <[_]>::into_vec(
                            ::alloc::boxed::box_new([
                                &mut self.early_morning,
                                &mut self.morning,
                                &mut self.afternoon,
                                &mut self.evening,
                                &mut self.night,
                                &mut self.late_night,
                            ]),
                        ),
                    ),
                ]),
            )
        }
    }
    impl From<&TrackFile> for Fields {
        fn from(model: &TrackFile) -> Self {
            Self {
                teeth: FieldMeta {
                    id: "task_teeth",
                    label: "Teeth".to_string(),
                    value: FieldValue::Bool(model.tasks.teeth),
                },
                shower: FieldMeta {
                    id: "task_shower",
                    label: "Shower".to_string(),
                    value: FieldValue::Bool(model.tasks.shower),
                },
                coffee: FieldMeta {
                    id: "stat_coffee",
                    label: "Coffee".to_string(),
                    value: FieldValue::Int {
                        value: model.stats.coffee as isize,
                        min: Some(0),
                        max: None,
                    },
                },
                shit: FieldMeta {
                    id: "stat_shit",
                    label: "Shit".to_string(),
                    value: FieldValue::Int {
                        value: model.stats.shit as isize,
                        min: Some(0),
                        max: None,
                    },
                },
                sleep: FieldMeta {
                    id: "stat_sleep",
                    label: "Sleep Hours".to_string(),
                    value: FieldValue::optional_with(
                        model.stats.sleep_hours,
                        |hours| {
                            FieldValue::Int {
                                value: hours as isize,
                                min: Some(0),
                                max: None,
                            }
                        },
                    ),
                },
                early_morning: FieldMeta {
                    id: "mood_early_morning",
                    label: "Early Morning".to_string(),
                    value: FieldValue::Mood {
                        value: model.mood.early_morning,
                    },
                },
                morning: FieldMeta {
                    id: "mood_morning",
                    label: "Morning".to_string(),
                    value: FieldValue::Mood {
                        value: model.mood.morning,
                    },
                },
                afternoon: FieldMeta {
                    id: "mood_afternoon",
                    label: "Afternoon".to_string(),
                    value: FieldValue::Mood {
                        value: model.mood.afternoon,
                    },
                },
                evening: FieldMeta {
                    id: "mood_evening",
                    label: "Evening".to_string(),
                    value: FieldValue::Mood {
                        value: model.mood.evening,
                    },
                },
                night: FieldMeta {
                    id: "mood_night",
                    label: "Night".to_string(),
                    value: FieldValue::Mood {
                        value: model.mood.night,
                    },
                },
                late_night: FieldMeta {
                    id: "mood_late_night",
                    label: "Late Night".to_string(),
                    value: FieldValue::Mood {
                        value: model.mood.late_night,
                    },
                },
            }
        }
    }
    impl Fields {
        pub fn id_from_index(&self, index: usize) -> Option<&'static str> {
            Some(
                self
                    .groups()
                    .into_iter()
                    .map(|(_, fields)| fields)
                    .flatten()
                    .nth(index)?
                    .id,
            )
        }
    }
    pub struct State {
        model: TrackFile,
        fields: Fields,
        debug: String,
        active_field: usize,
        frame_counter: u32,
        pub quit_requested: bool,
    }
    impl State {
        pub fn new() -> color_eyre::Result<Self> {
            let model = TrackFile::load_or_create()?;
            let fields = Fields::from(&model);
            Ok(Self {
                model,
                fields,
                debug: String::new(),
                active_field: 0,
                frame_counter: 0,
                quit_requested: false,
            })
        }
        fn vertical(&mut self, direction: i32) {
            if direction == -1 {
                self.active_field = self.active_field.saturating_sub(1);
            } else if direction == 1 {
                self.active_field = self.active_field.saturating_add(1);
            }
            self.active_field = self.active_field.clamp(0, Fields::LEN);
        }
        pub fn update(&mut self) -> color_eyre::Result<()> {
            if crossterm::event::poll(Duration::from_micros(1))? {
                match crossterm::event::read()? {
                    Event::Key(key) => {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Char('Q') => {
                                self.quit_requested = true;
                            }
                            KeyCode::Char('j') | KeyCode::Char('J') | KeyCode::Down => {
                                self.vertical(1)
                            }
                            KeyCode::Char('k') | KeyCode::Char('K') | KeyCode::Up => {
                                self.vertical(-1)
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            self.frame_counter += 1;
            self.debug = ::alloc::__export::must_use({
                ::alloc::fmt::format(
                    format_args!("fc={0}; ai={1}", self.frame_counter, self.active_field),
                )
            });
            Ok(())
        }
        pub fn render(&self, frame: &mut Frame) {
            let layout = Layout::new(
                    Direction::Vertical,
                    [Constraint::Fill(1), Constraint::Length(1)],
                )
                .split(frame.area().inner(Margin::new(4, 1)));
            render_fields(
                frame,
                layout[0],
                &self.model,
                &self.fields,
                self.fields.id_from_index(self.active_field),
            );
            frame.render_widget(self.debug.clone(), layout[1]);
        }
    }
    enum FieldValue {
        Bool(bool),
        Int { value: isize, min: Option<isize>, max: Option<isize> },
        Mood { value: Option<usize> },
        Optional(Option<Box<FieldValue>>),
    }
    #[automatically_derived]
    impl ::core::clone::Clone for FieldValue {
        #[inline]
        fn clone(&self) -> FieldValue {
            match self {
                FieldValue::Bool(__self_0) => {
                    FieldValue::Bool(::core::clone::Clone::clone(__self_0))
                }
                FieldValue::Int { value: __self_0, min: __self_1, max: __self_2 } => {
                    FieldValue::Int {
                        value: ::core::clone::Clone::clone(__self_0),
                        min: ::core::clone::Clone::clone(__self_1),
                        max: ::core::clone::Clone::clone(__self_2),
                    }
                }
                FieldValue::Mood { value: __self_0 } => {
                    FieldValue::Mood {
                        value: ::core::clone::Clone::clone(__self_0),
                    }
                }
                FieldValue::Optional(__self_0) => {
                    FieldValue::Optional(::core::clone::Clone::clone(__self_0))
                }
            }
        }
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for FieldValue {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            match self {
                FieldValue::Bool(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Bool",
                        &__self_0,
                    )
                }
                FieldValue::Int { value: __self_0, min: __self_1, max: __self_2 } => {
                    ::core::fmt::Formatter::debug_struct_field3_finish(
                        f,
                        "Int",
                        "value",
                        __self_0,
                        "min",
                        __self_1,
                        "max",
                        &__self_2,
                    )
                }
                FieldValue::Mood { value: __self_0 } => {
                    ::core::fmt::Formatter::debug_struct_field1_finish(
                        f,
                        "Mood",
                        "value",
                        &__self_0,
                    )
                }
                FieldValue::Optional(__self_0) => {
                    ::core::fmt::Formatter::debug_tuple_field1_finish(
                        f,
                        "Optional",
                        &__self_0,
                    )
                }
            }
        }
    }
    impl FieldValue {
        pub fn optional_with<T>(value: Option<T>, mapper: fn(T) -> FieldValue) -> Self {
            Self::optional(value.map(mapper))
        }
        pub fn optional(value: Option<FieldValue>) -> Self {
            FieldValue::Optional(value.map(Box::new))
        }
    }
    fn render_fields(
        frame: &mut Frame,
        area: Rect,
        model: &TrackFile,
        fields: &Fields,
        active_field: Option<&'static str>,
    ) {
        let groups = fields
            .groups()
            .into_iter()
            .map(|(label, fields)| {
                (
                    label,
                    fields
                        .into_iter()
                        .map(|field| {
                            (
                                field,
                                active_field
                                    .map(|active_id| active_id == field.id)
                                    .unwrap_or_default(),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>();
        let day_group_size = 2;
        let group_count = groups.len();
        let total_fields = groups.iter().map(|(_, g)| g.len()).sum::<usize>();
        let row_count = day_group_size + group_count * 2 + total_fields;
        let rows = Layout::new(
                Direction::Vertical,
                std::iter::repeat(Constraint::Length(1)).take(row_count),
            )
            .split(area);
        frame.render_widget("[day]", rows[0]);
        frame
            .render_widget(
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(format_args!("date={0}", model.day.date))
                }),
                rows[1],
            );
        let mut row_index = day_group_size;
        let mut field_index = 0;
        for (group, fields) in groups.iter() {
            row_index += 1;
            frame
                .render_widget(
                    ::alloc::__export::must_use({
                        ::alloc::fmt::format(format_args!("[{0}]", group))
                    }),
                    rows[row_index],
                );
            row_index += 1;
            for (field, active) in fields {
                render_field(frame, rows[row_index], field, *active);
                row_index += 1;
                field_index += 1;
            }
        }
    }
    fn render_field_value(value: &FieldValue) -> String {
        match value {
            FieldValue::Bool(value) => {
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("{0}", if *value { "yes" } else { "no" }),
                    )
                })
            }
            FieldValue::Int { value, .. } => value.to_string(),
            FieldValue::Mood { value: Some(value) } => {
                let lit = *value;
                let unlit = 5 - lit;
                ::alloc::__export::must_use({
                    ::alloc::fmt::format(
                        format_args!("{0}{1}", "★".repeat(lit), "☆".repeat(unlit)),
                    )
                })
            }
            FieldValue::Optional(Some(value)) => render_field_value(value),
            FieldValue::Mood { value: None } => "unset".to_string(),
            FieldValue::Optional(None) => "unset".to_string(),
        }
    }
    fn render_field(frame: &mut Frame, area: Rect, field: &FieldMeta, active: bool) {
        let value = render_field_value(&field.value);
        let text = ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("{0}={1}", field.label, value))
        });
        let active_style = Style::default().fg(Color::Green);
        let inactive_style = Style::default().fg(Color::White);
        let widget = Paragraph::new(text)
            .style(if active { active_style } else { inactive_style });
        frame.render_widget(widget, area);
    }
}
fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(main_loop)?;
    Ok(())
}
fn main_loop(terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
    let mut state = State::new()?;
    while !state.quit_requested {
        state.update()?;
        terminal
            .draw(|frame| {
                state.render(frame);
            })?;
    }
    Ok(())
}
