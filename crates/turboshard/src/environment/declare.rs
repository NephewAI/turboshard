//! The macro that declares the action struct with its input names.

/// Declares `DeclaredAction` from attributes, inputs and outputs, split by `;`.
macro_rules! action_struct {
    (
        $(#[$meta:meta])*
        ;
        $($(#[$imeta:meta])* $input:ident,)*
        ;
        $($(#[$ometa:meta])* $output:ident,)*
    ) => {
        $(#[$meta])*
        pub struct DeclaredAction {
            $($(#[$imeta])* pub(super) $input: String,)*
            $($(#[$ometa])* pub(super) $output: String,)*
        }

        impl DeclaredAction {
            /// The input fields' names, as written in the struct.
            pub(super) const INPUT_FIELDS: &'static [&'static str] =
                &[$(stringify!($input)),*];
        }
    };
}
