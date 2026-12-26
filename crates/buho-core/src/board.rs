//! The status board: one line for each source, and the decision what is worth a reaction.

use buho_params as p;
use buho_proto::{Icon, Priority, Source, State, StateReport};
use heapless::Vec;

use crate::Ms;

/// Sources it can remember at the same time.
pub const SLOTS: usize = 16;

const fn s(seconds: u32) -> Ms {
    seconds as Ms * 1000
}

/// Something to react to, once.
#[derive(Clone, Debug, PartialEq)]
pub struct Reaction {
    /// What.
    pub state: State,
    /// Who.
    pub source: Source,
    /// How important.
    pub priority: Priority,
    /// How many.
    pub count: Option<u32>,
    /// With which picture.
    pub icon: Option<Icon>,
    /// It asked before.
    pub again: bool,
}

#[derive(Clone, Debug)]
struct Slot {
    report: StateReport,
    /// When this state began.
    since: Ms,
    /// Last news from the source.
    news: Ms,
    /// Reactions so far.
    played: u8,
    seen: bool,
    /// A reaction is wanted.
    due: bool,
}

/// What stands on the board as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Somebody waits for an answer and nobody has seen it.
    NeedsYou,
    /// Something runs.
    Working,
    /// Nothing.
    Idle,
}

/// Who reported what.
#[derive(Clone, Debug, Default)]
pub struct Board {
    slots: Vec<Slot, SLOTS>,
    /// Program and state of the last reactions, for the cooldowns. They outlive the slots.
    recent: heapless::Deque<(u32, State, Ms), SLOTS>,
}

const fn rank(state: State) -> u8 {
    match state {
        State::NeedsYou => 5,
        State::Failed => 4,
        State::Message => 3,
        State::Done => 2,
        State::Working => 1,
        State::Idle => 0,
    }
}

const fn cooldown(state: State) -> Ms {
    match state {
        State::Message => s(p::BEHAVIOUR_MESSAGE_COOLDOWN_S),
        State::NeedsYou => s(p::BEHAVIOUR_ASK_COOLDOWN_S),
        _ => s(p::BEHAVIOUR_DONE_COOLDOWN_S),
    }
}

/// Short states leave the board after their reaction.
const fn short(state: State) -> bool {
    matches!(state, State::Done | State::Failed | State::Message)
}

fn program(source: &Source) -> u32 {
    source.program().bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

impl Board {
    /// A source reports.
    pub fn report(&mut self, now: Ms, mut report: StateReport) {
        if report.state == State::Idle {
            self.slots.retain(|x| x.report.source != report.source);
            return;
        }
        if let Some(slot) = self.slots.iter_mut().find(|x| x.report.source == report.source) {
            slot.news = now;
            if report.state == State::Done
                && slot.report.state == State::Working
                && now < slot.since + s(p::BEHAVIOUR_SHORT_JOB_S)
            {
                report.priority = Priority::Low; // you were still looking at it
            }
            if slot.report.state == report.state {
                slot.report = report; // the same again: the numbers are new, the reaction is not
                return;
            }
        }
        self.slots.retain(|x| x.report.source != report.source);
        let due = report.state != State::Working && !self.cooling(now, &report);
        if short(report.state) && !due {
            return;
        }
        if self.slots.is_full() {
            let least = (0..self.slots.len()).min_by_key(|&i| (rank(self.slots[i].report.state), self.slots[i].news));
            if let Some(i) = least {
                self.slots.swap_remove(i);
            }
        }
        let _ = self.slots.push(Slot { report, since: now, news: now, played: 0, seen: false, due });
    }

    fn cooling(&self, now: Ms, r: &StateReport) -> bool {
        let who = program(&r.source);
        self.recent.iter().any(|(w, st, at)| *w == who && *st == r.state && now < at + cooldown(r.state))
    }

    /// Forgets a source, everything below it, or all.
    pub fn clear(&mut self, pattern: Option<&Source>) {
        self.slots.retain(|x| pattern.is_some_and(|p| !x.report.source.matches(p)));
    }

    /// A pat: everybody who waits has been seen. Returns how many were new.
    pub fn seen(&mut self) -> u8 {
        let mut n = 0;
        for x in self.slots.iter_mut().filter(|x| x.report.state == State::NeedsYou && !x.seen) {
            (x.seen, x.due) = (true, false);
            n += 1;
        }
        n
    }

    /// How many wait for an answer, seen or not.
    pub fn waiting(&self) -> u8 {
        self.slots.iter().filter(|x| x.report.state == State::NeedsYou).count() as u8
    }

    /// What stands now, with the source that comes first.
    pub fn standing(&self) -> (Standing, Option<&Source>) {
        let first = |st: State| {
            self.slots
                .iter()
                .filter(|x| x.report.state == st && !x.seen)
                .max_by_key(|x| (x.report.priority as u8, Ms::MAX - x.since))
                .map(|x| &x.report.source)
        };
        if let Some(source) = first(State::NeedsYou) {
            return (Standing::NeedsYou, Some(source));
        }
        first(State::Working).map_or((Standing::Idle, None), |source| (Standing::Working, Some(source)))
    }

    /// Time passes: old jobs are forgotten, reactions that waited too long are dropped, unanswered questions come back.
    pub fn tick(&mut self, now: Ms) {
        self.slots.retain(|x| match x.report.state {
            State::Working => now < x.news + s(x.report.ttl_s.unwrap_or(p::BEHAVIOUR_WORKING_TTL_S)),
            st if short(st) => x.due && now < x.since + s(p::BEHAVIOUR_STALE_AFTER_S),
            _ => true,
        });
        for x in self.slots.iter_mut().filter(|x| x.report.state == State::NeedsYou && !x.seen && !x.due) {
            let next = p::BEHAVIOUR_REMIND_AFTER_S.get(usize::from(x.played.max(1)) - 1);
            if next.is_some_and(|after| now >= x.since + s(*after)) {
                x.due = true;
                x.played = x.played.max(1);
            }
        }
    }

    /// The next reaction, most important first. Taking it means it is played.
    pub fn take(&mut self, now: Ms) -> Option<Reaction> {
        let i = (0..self.slots.len()).filter(|&i| self.slots[i].due).max_by_key(|&i| {
            let x = &self.slots[i];
            (rank(x.report.state), x.report.priority as u8, Ms::MAX - x.since)
        })?;
        let (who, state) = (program(&self.slots[i].report.source), self.slots[i].report.state);
        if self.recent.is_full() {
            self.recent.pop_front();
        }
        let _ = self.recent.push_back((who, state, now));
        let x = &mut self.slots[i];
        let reaction = Reaction {
            state,
            source: x.report.source.clone(),
            priority: x.report.priority,
            count: x.report.count,
            icon: x.report.icon,
            again: x.played > 0,
        };
        x.due = false;
        x.played = x.played.saturating_add(1);
        if short(state) {
            self.slots.swap_remove(i);
        }
        Some(reaction)
    }

    /// Whether a question waits for its reaction: it may interrupt.
    pub fn urgent(&self) -> bool {
        self.slots.iter().any(|x| x.due && x.report.state == State::NeedsYou)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn src(t: &str) -> Source {
        Source::new(t).unwrap()
    }

    fn say(b: &mut Board, now: Ms, state: State, source: &str) {
        b.report(now, StateReport::new(state, src(source)));
    }

    /// Runs the board for a while and collects when it reacted to what.
    fn reactions(b: &mut Board, from: Ms, to: Ms) -> Vec<(Ms, State, bool), 64> {
        let mut out = Vec::new();
        for now in (from..to).step_by(100) {
            b.tick(now);
            if let Some(r) = b.take(now) {
                out.push((now, r.state, r.again)).unwrap();
            }
        }
        out
    }

    #[test]
    fn a_question_stays_and_asks_again_until_it_is_answered() {
        let mut b = Board::default();
        say(&mut b, 0, State::NeedsYou, "claude/a");
        let r = reactions(&mut b, 0, 2_000_000);
        let times: std::vec::Vec<Ms> = r.iter().map(|x| x.0 / 1000).collect();
        assert_eq!(times, [0, 20, 60, 180, 600]);
        assert!(!r[0].2 && r[1..].iter().all(|x| x.2));
        assert_eq!(b.standing().0, Standing::NeedsYou);
        say(&mut b, 2_000_000, State::Working, "claude/a");
        assert_eq!((b.standing().0, b.waiting()), (Standing::Working, 0));
    }

    #[test]
    fn a_pat_ends_the_asking_but_not_the_waiting() {
        let mut b = Board::default();
        say(&mut b, 0, State::NeedsYou, "claude/a");
        say(&mut b, 10, State::NeedsYou, "deploy");
        assert_eq!((b.seen(), b.seen()), (2, 0));
        assert_eq!((b.standing().0, b.waiting()), (Standing::Idle, 2));
        assert!(reactions(&mut b, 0, 1_000_000).is_empty());
    }

    #[test]
    fn one_session_does_not_answer_for_another() {
        let mut b = Board::default();
        say(&mut b, 0, State::NeedsYou, "claude/a/bash");
        say(&mut b, 5000, State::Done, "claude/b");
        b.clear(Some(&src("claude/b/")));
        assert_eq!(b.waiting(), 1);
        b.clear(Some(&src("claude/a/")));
        assert_eq!(b.waiting(), 0);
    }

    #[test]
    fn the_same_event_twice_is_one_reaction() {
        let mut b = Board::default();
        let mut n = 0;
        for i in 0..50 {
            say(&mut b, i * 200, State::Message, if i % 2 == 0 { "chat/a" } else { "chat/b" });
            n += reactions(&mut b, i * 200, i * 200 + 200).len();
        }
        assert_eq!(n, 1);
        say(&mut b, 40_000, State::Message, "chat/a");
        assert_eq!(reactions(&mut b, 40_000, 41_000).len(), 1, "after the cooldown it is news again");
    }

    #[test]
    fn important_first_and_too_late_is_too_late() {
        let mut b = Board::default();
        say(&mut b, 0, State::Done, "a");
        say(&mut b, 1, State::Failed, "b");
        say(&mut b, 2, State::NeedsYou, "c");
        b.tick(10);
        assert_eq!(b.take(10).unwrap().state, State::NeedsYou);
        assert_eq!(b.take(10).unwrap().state, State::Failed);
        b.tick(60_000);
        assert_ne!(b.take(60_000).map(|r| r.state), Some(State::Done));
    }

    #[test]
    fn a_short_job_ends_without_a_dance() {
        for (took, priority) in [(3000, Priority::Low), (s(p::BEHAVIOUR_SHORT_JOB_S), Priority::Normal)] {
            let mut b = Board::default();
            say(&mut b, 0, State::Working, "run/x");
            say(&mut b, took / 2, State::Working, "run/x");
            say(&mut b, took, State::Done, "run/x");
            assert_eq!(b.take(took).unwrap().priority, priority);
        }
    }

    #[test]
    fn a_job_without_news_is_forgotten() {
        let mut b = Board::default();
        say(&mut b, 0, State::Working, "run/x");
        b.tick(s(p::BEHAVIOUR_WORKING_TTL_S) - 1);
        assert_eq!(b.standing().0, Standing::Working);
        b.tick(s(p::BEHAVIOUR_WORKING_TTL_S));
        assert_eq!(b.standing().0, Standing::Idle);
    }

    #[test]
    fn a_full_board_keeps_the_questions() {
        let mut b = Board::default();
        say(&mut b, 0, State::NeedsYou, "claude/a");
        for i in 0..100 {
            say(&mut b, i, State::Working, &format!("run/{i}"));
        }
        assert_eq!(b.waiting(), 1);
    }
}
