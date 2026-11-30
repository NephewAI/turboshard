//! The macro that declares the action struct with its input names.

/// Declares `DeclaredAction`; each description is also its field's doc.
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
            /// The input fields' names, as written in the struct.
            pub(super) const INPUT_FIELDS: &'static [&'static str] =
                &[$(stringify!($input)),*];
        }
    };
}
