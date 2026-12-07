//! The `action_struct` macro, which declares the action struct and the list of
//! its input names.

/// Declares `DeclaredAction` with its inputs and outputs, and uses each
/// description as both the action description and the field's doc.
macro_rules! action_struct {
    (
        $(#[$meta:meta])*
        ;
        $($input:ident $(as $name:tt)? = $default:tt : $idesc:tt,)*
        ;
        $($output:ident : $odesc:tt,)*
    ) => {
        $(#[$meta])*
        pub struct DeclaredAction {
            $(
                #[doc = $idesc]
                #[input(
                    $(name = $name,)?
                    description = $idesc,
                    default = $default
                )]
                pub(super) $input: String,
            )*
            $(
                #[doc = $odesc]
                #[output(description = $odesc)]
                pub(super) $output: String,
            )*
        }

        impl DeclaredAction {
            /// The input field names as written in the struct, with
            /// underscores.
            pub(super) const INPUT_FIELDS: &'static [&'static str] =
                &[$(stringify!($input)),*];
        }
    };
}
