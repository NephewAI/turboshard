//! The hand-built repositories of the corpus.

use crate::handmade::{Content, Handmade};

/// Repositories built to hit the awkward cases of the shared walk.
pub(crate) static HANDMADE: [Handmade; 7] = [
    Handmade {
        name: "gitignored inputs",
        ignore: "dist\n*.log\n.env.local\n",
        entries: &[
            ("packages/a/dist/out.js", Content::File),
            ("packages/a/debug.log", Content::File),
            ("packages/a/.env.local", Content::File),
            ("packages/a/src/keep.ts", Content::File),
        ],
    },
    Handmade {
        name: "symlinks inside",
        ignore: "",
        entries: &[
            ("packages/a/real/file.ts", Content::File),
            ("packages/a/link.ts", Content::LinkTo("real/file.ts")),
            ("packages/a/linked", Content::LinkTo("real")),
            ("packages/a/cycle", Content::LinkTo(".")),
        ],
    },
    Handmade {
        name: "symlinks outside and dangling",
        ignore: "",
        entries: &[
            ("packages/a/escape", Content::LinkTo("../../../outside")),
            ("packages/a/dangling.ts", Content::LinkTo("missing.ts")),
            ("packages/a/src/a.ts", Content::File),
        ],
    },
    Handmade {
        name: "nested packages",
        ignore: "",
        entries: &[
            ("packages/a/nested/package.json", Content::File),
            ("packages/a/nested/src/inner.ts", Content::File),
            ("packages/a/nested/deeper/more/package.json", Content::File),
            ("packages/a/src/outer.ts", Content::File),
        ],
    },
    Handmade {
        name: "dotfiles",
        ignore: "",
        entries: &[
            ("packages/a/.env", Content::File),
            ("packages/a/.env.local", Content::File),
            ("packages/a/.hidden/x.ts", Content::File),
            ("packages/a/.dotfile", Content::File),
            ("packages/a/src/.gitkeep", Content::File),
        ],
    },
    Handmade {
        name: "negations",
        ignore: "",
        entries: &[
            ("packages/a/src/a.ts", Content::File),
            ("packages/a/src/gen/g.ts", Content::File),
            ("packages/a/src/gen/deep/d.ts", Content::File),
            ("packages/a/dist/o.js", Content::File),
            ("packages/a/lib/l.ts", Content::File),
        ],
    },
    Handmade {
        name: "unicode names",
        ignore: "",
        entries: &[
            ("packages/a/日本語/файл.ts", Content::File),
            ("packages/a/has space/two words.ts", Content::File),
            ("packages/a/src/Ünï.ts", Content::File),
            ("packages/a/src/index.ts", Content::File),
        ],
    },
];
