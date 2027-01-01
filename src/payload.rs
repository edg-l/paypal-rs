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
/// are written without their `Option`. `as "name"` after a type is the name of the field in the api.
///
/// `without_new` in front leaves `new` to be written by hand.
macro_rules! payload {
    (@struct
        $(#[$meta:meta])*
        pub struct $name:ident {
            $($(#[$r_doc:meta])* pub $r:ident: $r_ty:ty $(as $r_name:literal)?,)*
            $(default: $($(#[$d_doc:meta])* pub $d:ident: $d_ty:ty,)+)?
            $(optional: $($(#[$o_doc:meta])* pub $o:ident: $o_ty:ty $(as $o_name:literal)?,)+)?
        }
    ) => {
        $(#[$meta])*
        pub struct $name {
            $($(#[$r_doc])* $(#[serde(rename = $r_name)])? pub $r: $r_ty,)*
            $($($(#[$d_doc])* #[serde(default)] pub $d: $d_ty,)+)?
            $($(
                $(#[$o_doc])*
                #[serde(skip_serializing_if = "Option::is_none" $(, rename = $o_name)?)]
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
            $($(#[$r_doc:meta])* pub $r:ident: $r_ty:ty $(as $r_name:literal)?,)*
            $(default: $($(#[$d_doc:meta])* pub $d:ident: $d_ty:ty,)+)?
            $(optional: $($(#[$o_doc:meta])* pub $o:ident: $o_ty:ty $(as $o_name:literal)?,)+)?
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
