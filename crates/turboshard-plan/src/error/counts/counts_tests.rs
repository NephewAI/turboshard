//! Property tests for how an unserved task prints.

use bolero::check;

use super::*;

#[test]
fn an_unserved_task_prints_its_id_then_each_need_comma_separated() {
    check!().with_type::<UnservedTask>().for_each(|unserved| {
        let text = unserved.to_string();
        let head = format!("{} needs ", unserved.task);
        let needs: Vec<String> =
            unserved.needs.iter().map(ToString::to_string).collect();
        let rest = text.strip_prefix(&head).unwrap_or_default();
        assert_eq!(rest.len(), needs.join(", ").len());
        assert!(
            needs.iter().all(|need| rest.contains(need.as_str())),
            "{text}"
        );
    });
}
