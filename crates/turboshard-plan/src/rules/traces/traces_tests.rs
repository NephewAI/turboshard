//! Property tests for the sampling rate and the traces config.

use bolero::check;

use super::*;

#[test]
fn a_rate_reads_back_as_the_text_it_was_written_from() {
    check!().with_type::<SampleRate>().for_each(|rate| {
        assert_eq!(&rate.to_string().parse::<SampleRate>().unwrap(), rate);
    });
}

#[test]
fn a_rate_is_accepted_exactly_when_it_is_one_over_a_positive_u16() {
    check!()
        .with_type::<(u32, u32)>()
        .for_each(|(top, bottom)| {
            let made = format!("{top}/{bottom}").parse::<SampleRate>();
            assert_eq!(made.is_ok(), *top == 1 && (1..=65535).contains(bottom));
        });
}

#[test]
fn text_that_a_rate_accepts_reads_back_unchanged() {
    check!().with_type::<String>().for_each(|text| {
        if let Ok(rate) = text.parse::<SampleRate>() {
            assert_eq!(rate.to_string(), *text);
        }
    });
}

#[test]
fn one_in_one_selects_every_run() {
    let every: SampleRate = "1/1".parse().unwrap();
    check!()
        .with_type::<RunId>()
        .for_each(|run| assert!(every.selects(*run)));
}

#[test]
fn a_run_chosen_at_a_rate_is_chosen_at_every_rate_that_divides_it() {
    check!().with_type::<(u8, u8, RunId)>().for_each(
        |(window, factor, run)| {
            let narrow = u16::from(*window).max(1);
            let wide = narrow.saturating_mul(u16::from(*factor).max(1));
            let wide_rate: SampleRate = format!("1/{wide}").parse().unwrap();
            let narrow_rate: SampleRate =
                format!("1/{narrow}").parse().unwrap();
            if wide.checked_rem(narrow) == Some(0) && wide_rate.selects(*run) {
                assert!(narrow_rate.selects(*run));
            }
        },
    );
}

#[test]
fn about_one_run_in_n_is_selected() {
    let rate: SampleRate = "1/20".parse().unwrap();
    check!().with_type::<u32>().for_each(|base| {
        let first = u64::from(*base);
        let chosen = (first..first + 4000)
            .filter(|id| rate.selects(RunId(*id)))
            .count();
        assert!((100..=320).contains(&chosen), "{chosen}");
    });
}

#[test]
fn a_config_traces_a_task_when_it_lists_none_or_lists_it() {
    check!().with_type::<(TracesConfig, TaskName)>().for_each(
        |(config, task)| {
            let listed = config.tasks.contains(task);
            assert_eq!(config.covers(task), config.tasks.is_empty() || listed);
        },
    );
}

#[test]
fn a_config_without_a_rate_never_records() {
    check!()
        .with_type::<(TracesConfig, RunId)>()
        .for_each(|(config, run)| {
            assert!(config.record.is_some() || !config.is_recording(*run));
        });
}
