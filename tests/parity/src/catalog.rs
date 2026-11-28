//! The hand-built repositories of the corpus.

use crate::handmade::{FileContent, HandmadeRepo};

/// Repositories built to hit the awkward cases of the shared walk.
pub(crate) static HANDMADE: [HandmadeRepo; 7] = [
    HandmadeRepo {
        name: "gitignored inputs",
        ignore: "dist\n*.log\n.env.local\n",
        entries: &[
            ("packages/a/dist/out.js", FileContent::File),
            ("packages/a/debug.log", FileContent::File),
            ("packages/a/.env.local", FileContent::File),
            ("packages/a/src/keep.ts", FileContent::File),
        ],
    },
    HandmadeRepo {
        name: "symlinks inside",
        ignore: "",
        entries: &[
            ("packages/a/real/file.ts", FileContent::File),
            ("packages/a/link.ts", FileContent::LinkTo("real/file.ts")),
            ("packages/a/linked", FileContent::LinkTo("real")),
            ("packages/a/cycle", FileContent::LinkTo(".")),
        ],
    },
    HandmadeRepo {
        name: "symlinks outside and dangling",
        ignore: "",
        entries: &[
            ("packages/a/escape", FileContent::LinkTo("../../../outside")),
            ("packages/a/dangling.ts", FileContent::LinkTo("missing.ts")),
            ("packages/a/src/a.ts", FileContent::File),
        ],
    },
    HandmadeRepo {
        name: "nested packages",
        ignore: "",
        entries: &[
            ("packages/a/nested/package.json", FileContent::File),
            ("packages/a/nested/src/inner.ts", FileContent::File),
            (
                "packages/a/nested/deeper/more/package.json",
                FileContent::File,
            ),
            ("packages/a/src/outer.ts", FileContent::File),
        ],
    },
    HandmadeRepo {
        name: "dotfiles",
        ignore: "",
        entries: &[
            ("packages/a/.env", FileContent::File),
            ("packages/a/.env.local", FileContent::File),
            ("packages/a/.hidden/x.ts", FileContent::File),
            ("packages/a/.dotfile", FileContent::File),
            ("packages/a/src/.gitkeep", FileContent::File),
        ],
    },
    HandmadeRepo {
        name: "negations",
        ignore: "",
        entries: &[
            ("packages/a/src/a.ts", FileContent::File),
            ("packages/a/src/gen/g.ts", FileContent::File),
            ("packages/a/src/gen/deep/d.ts", FileContent::File),
            ("packages/a/dist/o.js", FileContent::File),
            ("packages/a/lib/l.ts", FileContent::File),
        ],
    },
    HandmadeRepo {
        name: "unicode names",
        ignore: "",
        entries: &[
            ("packages/a/日本語/файл.ts", FileContent::File),
            ("packages/a/has space/two words.ts", FileContent::File),
            ("packages/a/src/Ünï.ts", FileContent::File),
            ("packages/a/src/index.ts", FileContent::File),
        ],
    },
];
