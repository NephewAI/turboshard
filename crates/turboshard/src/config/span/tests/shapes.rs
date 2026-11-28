use bolero::{TypeGenerator, check};

use crate::config::SourceText;
use crate::config::span::{KeyPath, SpanIndex};
use crate::config::tests::support::CaseError;

/// A value under `key`, in flow or block style.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Shape {
    FlowList,
    EmptyFlowList,
    FlowMap,
    EmptyFlowMap,
    NestedFlow,
    BlockList,
    BlockMap,
    ListOfCollections,
    Scalar,
}

impl Shape {
    /// The document, and the text its `key` value spans.
    fn document(self) -> (&'static str, &'static str) {
        match self {
            Self::FlowList => ("key: [2, 3]\nnext: 1\n", "[2, 3]"),
            Self::EmptyFlowList => ("key: []\nnext: 1\n", "[]"),
            Self::FlowMap => ("key: {a: 1, b: 2}\nnext: 1\n", "{a: 1, b: 2}"),
            Self::EmptyFlowMap => ("key: {}\nnext: 1\n", "{}"),
            Self::NestedFlow => {
                ("key: [[1], {a: 2}]\nnext: 1\n", "[[1], {a: 2}]")
            }
            Self::BlockList => ("key:\n  - 2\n  - 3\nnext: 1\n", "- 2\n  - 3"),
            Self::BlockMap => {
                ("key:\n  a: 1\n  b: 2\nnext: 1\n", "a: 1\n  b: 2")
            }
            Self::ListOfCollections => {
                ("key:\n  - [1]\n  - {a: 2}\nnext: 1\n", "- [1]\n  - {a: 2}")
            }
            Self::Scalar => ("key: 4\nnext: 1\n", "4"),
        }
    }
}

#[test]
fn a_collection_spans_all_of_its_text_in_flow_or_block_style() {
    check!()
        .with_type::<Shape>()
        .exhaustive()
        .for_each(|shape| {
            let (text, whole) = shape.document();
            let source = SourceText::from(text.to_owned());
            let spans = SpanIndex::from_yaml(&"c.yml".into(), &source)?;
            let span = spans.get(&KeyPath::root().key("key"));
            let found = span.map(|span| source.covered(span.value));
            assert_eq!(found, Some(whole));
            Ok::<(), CaseError>(())
        });
}
