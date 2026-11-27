//! The text newtypes of the protocols.

text_type!(
    /// Text for a person: an annotation's message, or a masked line.
    Message
);

text_type!(
    /// A short heading: an annotation's title, or a log group's name.
    Title
);

text_type!(
    /// A path as an annotation names it, relative to the workspace.
    SourcePath
);

text_type!(
    /// The value of an action output.
    OutputValue
);

text_type!(
    /// Markdown for the step summary.
    Markdown
);

text_type!(
    /// The name of an entry in a file command's file.
    EntryName
);

text_type!(
    /// The value of an entry in a file command's file.
    EntryValue
);
