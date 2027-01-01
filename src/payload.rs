//! The macro that defines the types which a user of the crate fills in.

/// A value that a field accepts.
///
/// Text fields take `&str` and `String`, lists take arrays and `Vec`, and every field takes its own type.
pub trait IntoField<T> {
    /// Returns the value of the field.
    fn into_field(self) -> T;
}

impl<T> IntoField<T> for T {
    fn into_field(self) -> T {
        self
    }
}

impl IntoField<String> for &str {
    fn into_field(self) -> String {
        self.to_string()
    }
}

impl IntoField<String> for &String {
    fn into_field(self) -> String {
        self.clone()
    }
}

impl<T, const N: usize> IntoField<Vec<T>> for [T; N] {
    fn into_field(self) -> Vec<T> {
        self.into()
    }
}

impl<const N: usize> IntoField<Vec<String>> for [&str; N] {
    fn into_field(self) -> Vec<String> {
        self.map(str::to_string).into()
    }
}

/// Defines a struct with a `new` function that takes the required fields, and a chainable method for each field.
///
/// The required fields come first. Those after `default:` start with the default of their type. Those after `optional:`
/// are written without their `Option`. `as "name"` after a type is the name of the field in the api, and
/// `=> "function"` is what writes it.
///
/// `without_new` in front leaves `new` to be written by hand.
macro_rules! payload {
    (@struct
        $(#[$meta:meta])*
        pub struct $name:ident {
            $($(#[$r_doc:meta])* pub $r:ident: $r_ty:ty $(as $r_name:literal)? $(=> $r_with:literal)?,)*
            $(default: $($(#[$d_doc:meta])* pub $d:ident: $d_ty:ty,)+)?
            $(optional: $($(#[$o_doc:meta])* pub $o:ident: $o_ty:ty $(as $o_name:literal)? $(=> $o_with:literal)?,)+)?
        }
    ) => {
        $(#[$meta])*
        pub struct $name {
            $($(#[$r_doc])* $(#[serde(rename = $r_name)])? $(#[serde(serialize_with = $r_with)])? pub $r: $r_ty,)*
            $($($(#[$d_doc])* #[serde(default)] pub $d: $d_ty,)+)?
            $($(
                $(#[$o_doc])*
                #[serde(default, skip_serializing_if = "Option::is_none" $(, rename = $o_name)?)]
                $(#[serde(serialize_with = $o_with)])?
                pub $o: Option<$o_ty>,
            )+)?
        }

        impl $name {
            $(
                $(#[$r_doc])*
                pub fn $r(mut self, $r: impl $crate::payload::IntoField<$r_ty>) -> Self {
                    self.$r = $r.into_field();
                    self
                }
            )*
            $($(
                $(#[$d_doc])*
                pub fn $d(mut self, $d: impl $crate::payload::IntoField<$d_ty>) -> Self {
                    self.$d = $d.into_field();
                    self
                }
            )+)?
            $($(
                $(#[$o_doc])*
                pub fn $o(mut self, $o: impl $crate::payload::IntoField<$o_ty>) -> Self {
                    self.$o = Some($o.into_field());
                    self
                }
            )+)?
        }
    };
    (@new
        $(#[$meta:meta])*
        pub struct $name:ident {
            $($(#[$r_doc:meta])* pub $r:ident: $r_ty:ty $(as $r_name:literal)? $(=> $r_with:literal)?,)*
            $(default: $($(#[$d_doc:meta])* pub $d:ident: $d_ty:ty,)+)?
            $(optional: $($(#[$o_doc:meta])* pub $o:ident: $o_ty:ty $(as $o_name:literal)? $(=> $o_with:literal)?,)+)?
        }
    ) => {
        impl $name {
            /// Creates it from the required fields. The methods named after the other fields set those.
            #[allow(clippy::new_without_default)]
            pub fn new($($r: impl $crate::payload::IntoField<$r_ty>),*) -> Self {
                Self {
                    $($r: $r.into_field(),)*
                    $($($d: Default::default(),)+)?
                    $($($o: None,)+)?
                }
            }
        }
    };
    (without_new $($definition:tt)*) => {
        $crate::payload::payload! { @struct $($definition)* }
    };
    ($($definition:tt)*) => {
        $crate::payload::payload! { @struct $($definition)* }
        $crate::payload::payload! { @new $($definition)* }
    };
}

pub(crate) use payload;

/// Writes dates as PayPal reads them. It refuses the nanoseconds that the current time has.
pub(crate) mod date {
    use chrono::{DateTime, SecondsFormat, Utc};
    use serde::Serializer;

    /// A date that a field holds, with or without an `Option`.
    pub trait Date {
        fn get(&self) -> Option<&DateTime<Utc>>;
    }

    impl Date for DateTime<Utc> {
        fn get(&self) -> Option<&DateTime<Utc>> {
            Some(self)
        }
    }

    impl Date for Option<DateTime<Utc>> {
        fn get(&self) -> Option<&DateTime<Utc>> {
            self.as_ref()
        }
    }

    /// Writes a date in whole seconds, which most endpoints accept.
    pub fn seconds<S: Serializer>(date: &impl Date, serializer: S) -> Result<S::Ok, S::Error> {
        write(date, SecondsFormat::Secs, serializer)
    }

    /// Writes a date with milliseconds, without which the disputes api refuses it.
    pub fn milliseconds<S: Serializer>(date: &impl Date, serializer: S) -> Result<S::Ok, S::Error> {
        write(date, SecondsFormat::Millis, serializer)
    }

    fn write<S: Serializer>(date: &impl Date, format: SecondsFormat, serializer: S) -> Result<S::Ok, S::Error> {
        match date.get() {
            Some(date) => serializer.serialize_str(&date.to_rfc3339_opts(format, true)),
            None => serializer.serialize_none(),
        }
    }
}
