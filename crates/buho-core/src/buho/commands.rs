//! Lines from the computer.

use buho_params as p;
use buho_proto::{
    BenchPart, Code, Command, Event, Eye, Info, Joint, Look, Page, ROBOT, Rejected, Show, State, TouchKind, VERSION,
    decode,
};
use eyes_core::Expression;
use voice_core::{Mood, Telemetry};

use super::{Buho, OnShow, RawLook};
use crate::Ms;
use crate::bench::Bench;
use crate::card::{Card, number};
use crate::motion::{MAX, MIN, limit};

impl Buho {
    /// One line without its line end. A wrong line changes nothing and is reported.
    pub fn line(&mut self, now: Ms, line: &[u8]) {
        if line.iter().all(u8::is_ascii_whitespace) {
            return;
        }
        let done = decode(line).and_then(|(id, command)| {
            self.command(now, &command).map(|limited| (id, limited)).map_err(|e| e.with_id(id))
        });
        match done {
            Ok((Some(id), limited)) => self.emit(Event::Ack { id, limited }),
            Ok((None, _)) => {}
            Err(e) => {
                let about = heapless::String::try_from(e.about).unwrap_or_default();
                self.emit(Event::Error { id: e.id, code: e.code, about });
            }
        }
    }

    /// Says who it is. The firmware calls it when the port opens.
    pub fn introduce(&mut self) {
        let text = |t: &str| heapless::String::try_from(t).unwrap_or_default();
        let info = Info {
            robot: text(ROBOT),
            v: VERSION,
            fw: text(self.id.fw),
            serial: self.id.serial.clone(),
            sim: self.id.sim,
            reset: text(self.id.reset),
            yaw: (MIN[0], MAX[0]),
            pitch: (MIN[1], MAX[1]),
            eyes: self.eyes_there,
        };
        self.emit(Event::Info(info));
    }

    /// Does what a command says. Returns whether an angle had to be moved into the limits.
    pub fn command(&mut self, now: Ms, command: &Command) -> Result<bool, Rejected> {
        let host_is_new = self.host.replace(now).is_none();
        if self.bench.is_some()
            && !matches!(
                command,
                Command::Hello { .. }
                    | Command::Beat
                    | Command::Status
                    | Command::Stop
                    | Command::Bench { .. }
                    | Command::Trim { .. }
            )
        {
            return Err(Rejected::new(Code::Busy, "bench"));
        }
        if host_is_new {
            self.host_found(now);
        }
        match command {
            Command::Hello { .. } => self.introduce(),
            Command::Beat => {}
            Command::Status => {
                let report = self.report(now);
                self.emit(Event::Report(report));
            }
            Command::State(report) => {
                if report.state != State::Idle {
                    self.active = now;
                }
                self.board.report(now, report.clone());
            }
            Command::Clear { source } => self.board.clear(source.as_ref()),
            Command::Seen => self.touched(now, TouchKind::Pat),
            Command::Look(look) => return Ok(self.look(now, look)),
            Command::Face { face, hold_ms } => {
                let face = Expression::from_slug(face).ok_or(Rejected::new(Code::BadValue, "face"))?;
                self.stir(now);
                self.raw_face = Some((face, now + Ms::from(*hold_ms)));
                self.cue(now, face);
            }
            Command::Show(show) => {
                self.stir(now);
                self.show = Some(on_show(now, show));
            }
            Command::Page(Page { eye, page, data }) => {
                if let Some(to) = self.drawing[Self::side(*eye)].get_mut(usize::from(*page)) {
                    *to = *data;
                }
            }
            Command::Move { name, times } => {
                self.stir(now);
                self.play(now, *name, *times);
            }
            Command::Sound { sound } => {
                self.active = now;
                self.say(Mood::from_slug(sound.slug()).ok_or(Rejected::new(Code::BadValue, "sound"))?);
            }
            Command::Mode(m) => {
                self.mode.mute = m.mute.unwrap_or(self.mode.mute);
                self.mode.still = m.still.unwrap_or(self.mode.still);
                self.mode.quiet = m.quiet.unwrap_or(self.mode.quiet);
                self.mode.bright = m.bright.unwrap_or(self.mode.bright);
            }
            Command::Stop => {
                (self.bench, self.reaction) = (None, None);
                self.drop_raw();
                self.board.clear(None);
                self.motion.release();
                // Stay where it is instead of going back to a pose.
                self.raw_look = Some(RawLook { at: self.motion.at(), speed: 0.3, until: now + 5000 });
            }
            Command::Bench { part } => self.bench(now, *part),
            Command::Trim { joint, deg, save } => {
                match joint {
                    Joint::Yaw => self.trims.yaw = *deg,
                    Joint::Pitch => self.trims.pitch = *deg,
                }
                self.trims_to_save |= save;
            }
        }
        Ok(false)
    }

    fn look(&mut self, now: Ms, look: &Look) -> bool {
        self.stir(now);
        let from = self.raw_look.map_or(self.attitude(), |l| l.at);
        let (at, limited) = limit([look.yaw.unwrap_or(from[0]), look.pitch.unwrap_or(from[1])]);
        self.playing = None;
        self.raw_look = Some(RawLook { at, speed: look.speed, until: now + Ms::from(look.hold_ms) });
        limited
    }

    fn bench(&mut self, now: Ms, part: BenchPart) {
        self.drop_raw();
        (self.reaction, self.asleep, self.active) = (None, None, now);
        self.bench = (part != BenchPart::End).then_some(Bench { part, since: now, told: 0 });
        if part == BenchPart::Buzzer {
            self.sound = Some(voice_core::generate(Mood::Greeting, 1, &Telemetry::NEUTRAL));
        }
    }
}

fn on_show(now: Ms, show: &Show) -> OnShow {
    let text = show.text.clone().or_else(|| show.count.map(number)).map(Card::Text);
    let mut cards = [None, None];
    match (show.icon.map(Card::Icon), text) {
        // The robot's right display is the one a person reads first.
        (Some(icon), text) => {
            cards[Buho::side(Eye::Right)] = Some(icon);
            cards[Buho::side(Eye::Left)] = text;
        }
        (None, text) => cards = [text.clone(), text],
    }
    OnShow { cards, drawing: show.drawing, until: now + Ms::from(show.hold_ms) }
}

const _: () = assert!(p::MOTION_HOST_TIMEOUT_S >= 10, "the computer sends a sign of life every 4 seconds");
