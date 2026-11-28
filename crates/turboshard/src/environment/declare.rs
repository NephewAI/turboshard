//! The macro that declares the action struct with its input names.

/// Declares `Action` from its attributes, inputs and outputs, split by `;`.
macro_rules! action_struct {
    (
        $(#[$meta:meta])*
        ;
        $($(#[$imeta:meta])* $input:ident,)*
        ;
        $($(#[$ometa:meta])* $output:ident,)*
    ) => {
        $(#[$meta])*
        pub struct Action {
            $($(#[$imeta])* pub(super) $input: String,)*
            $($(#[$ometa])* pub(super) $output: String,)*
        }

        impl Action {
            /// The input fields' names, as written in the struct.
            pub(super) const INPUT_FIELDS: &'static [&'static str] =
                &[$(stringify!($input)),*];
        }
    };
}
