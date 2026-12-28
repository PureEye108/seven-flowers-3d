//! The last place: the garden inside. The left hand rises, the right hand turns around it, and the water of the inner
//! spring rises with them and gives the seven flowers to drink: three times. Then the right hand draws a bow of light
//! over the head, from one hip to the other and back: seven times. The bow protects the open flowers. Then: just sit.
use crate::earth_sim::DT;
use std::f32::consts::TAU;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Lift,
    Knot,
    Bow,
    /// worries and wind come and find no door
    Storm,
    Rest,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Say {
    Flower(usize),
    Top,
    Knot,
    Again,
    Spill,
    Round(usize),
    Storm,
    Rest,
    Bump,
}
#[derive(Default, Clone, Copy)]
pub struct Hands {
    /// how far the player turned the finger or the mouse in this moment (radians, always positive)
    pub turn: f32,
    /// the calm button: does it by itself, slowly
    pub hold: bool,
    pub tap: bool,
    /// where on the bow the finger is: 0 left hip of the child, 1 right hip
    pub to: Option<f32>,
}
pub const LIFTS: usize = 3;
pub const BOWS: usize = 7;
/// circles for one rise
pub const TURNS: f32 = 6.;
/// seconds of sitting at the end
pub const QUIET: f32 = 40.;
pub const FLY: usize = 9;
#[derive(Clone)]
pub struct Inner {
    pub t: f32,
    pub part: Part,
    pub round: usize,
    /// height of the left hand, 0 at the belly, 1 above the head
    pub y: f32,
    pub ang: f32,
    /// how quick the hands turn now, turns in a second
    pub pace: f32,
    pub knots: usize,
    pub tie: f32,
    /// falls back to the belly after a knot
    pub down: f32,
    pub drink: [f32; 7],
    pub bow: f32,
    pub goal: f32,
    /// half bows so far
    pub half: usize,
    pub spill: f32,
    pub rest: f32,
    pub storm: f32,
    pub open: bool,
    pub ev: Vec<Say>,
    pub bump: [f32; FLY],
}
/// where the seven flowers stand between belly and the top of the head
pub const SEAT: [f32; 7] = [0.0, 0.10, 0.20, 0.33, 0.46, 0.80, 1.0];
impl Inner {
    pub fn new() -> Inner {
        Inner { t: 0., part: Part::Lift, round: 0, y: 0., ang: 0., pace: 0., knots: 0, tie: 0., down: 0., drink: [0.; 7], bow: 0., goal: 0., half: 0, spill: 0., rest: 0., storm: 0., open: false, ev: vec![], bump: [0.; FLY] }
    }
    /// 0 bud .. 1 wide open
    pub fn bloom(&self, i: usize) -> f32 {
        let d = self.drink[i].clamp(0., 3.) / 3.;
        d * d * (3. - 2. * d)
    }
    pub fn bows(&self) -> usize {
        self.half / 2
    }
    pub fn step(&mut self, h: &Hands) {
        self.t += DT;
        self.spill = (self.spill - DT).max(0.);
        match self.part {
            Part::Lift => {
                if self.down > 0. {
                    // the hands come down again, empty
                    self.down = (self.down - DT / 1.4).max(0.);
                    self.y = self.down * self.down * (3. - 2. * self.down);
                    return;
                }
                // a finger can be quicker than the water: too quick only spills
                let v = (h.turn / TAU / DT).max(if h.hold { 0.75 } else { 0. });
                self.pace += (v - self.pace) * (DT * 5.).min(1.);
                let good = self.pace.min(1.15);
                if self.pace > 2.3 && self.spill <= 0. {
                    self.spill = 2.2;
                    self.ev.push(Say::Spill);
                }
                let good = if self.spill > 1. { 0. } else { good };
                self.ang += good.max(self.pace.min(1.5) * 0.3) * TAU * DT;
                let was = self.y;
                self.y = (self.y + good * DT / TURNS).min(1.);
                for (i, s) in SEAT.iter().enumerate() {
                    let s = 0.03 + s * 0.95;
                    if was < s && self.y >= s { self.ev.push(Say::Flower(i)); }
                    let full = (self.round + 1) as f32;
                    if self.y >= s && self.drink[i] < full { self.drink[i] = (self.drink[i] + DT * 0.7).min(full); }
                }
                if self.y >= 1. {
                    self.part = Part::Knot;
                    self.knots = 0;
                    self.tie = 0.;
                    self.pace = 0.;
                    self.ev.push(Say::Top);
                }
            }
            Part::Knot => {
                for q in &mut self.drink { *q = (*q + DT * 0.7).min((self.round + 1) as f32); }
                self.tie = (self.tie - DT / 0.9).max(0.);
                if self.tie <= 0. && self.knots <= self.round && (h.tap || h.hold) {
                    self.knots += 1;
                    self.tie = 1.;
                    self.ev.push(Say::Knot);
                } else if self.tie <= 0. && self.knots > self.round {
                    self.round += 1;
                    self.down = 1.;
                    if self.round == LIFTS {
                        self.part = Part::Bow;
                        self.ev.push(Say::Round(0));
                    } else {
                        self.part = Part::Lift;
                        self.ev.push(Say::Again);
                    }
                }
            }
            Part::Bow => {
                self.down = (self.down - DT / 1.4).max(0.);
                self.y = self.down;
                if self.down > 0. { return; }
                for q in &mut self.drink { *q = (*q + DT).min(3.); }
                let end = if self.half % 2 == 0 { 1. } else { 0. };
                let want = if h.hold { end } else { h.to.unwrap_or(self.bow) };
                // a calm hand: one way takes about two seconds
                let d = (want - self.bow).clamp(-0.62 * DT, 0.62 * DT);
                self.bow = (self.bow + d).clamp(0., 1.);
                if (self.bow - end).abs() < 0.035 {
                    self.half += 1;
                    if self.half % 2 == 0 { self.ev.push(Say::Round(self.half / 2)); }
                    if self.half == BOWS * 2 {
                        self.part = Part::Storm;
                        self.ev.push(Say::Storm);
                    }
                }
            }
            Part::Storm => {
                self.storm += DT;
                for i in 0..FLY {
                    let at = 1.6 + i as f32 * 0.75;
                    if self.storm >= at && self.storm - DT < at { self.ev.push(Say::Bump); }
                    if self.storm >= at { self.bump[i] += DT; }
                }
                if self.storm > 11. {
                    self.part = Part::Rest;
                    self.ev.push(Say::Rest);
                }
            }
            Part::Rest => {
                self.rest += DT;
                if self.rest > QUIET { self.open = true; }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn play(f: impl Fn(&Inner) -> Hands) -> Inner {
        let mut w = Inner::new();
        while w.t < 600. && !w.open { let h = f(&w); w.step(&h); w.ev.clear(); }
        w
    }
    #[test]
    fn the_garden_inside_can_be_finished() {
        // the calm button alone
        let w = play(|_| Hands { hold: true, ..Default::default() });
        println!("button: {:.0} s", w.t);
        assert!(w.open && w.drink.iter().all(|d| *d >= 3.) && w.half == 14);
        // a finger that draws circles and bows
        let w = play(|w| Hands { turn: 0.9 * TAU * DT, tap: (w.t * 60.) as i32 % 40 == 0, to: Some(if w.half % 2 == 0 { 1. } else { 0. }), ..Default::default() });
        println!("finger: {:.0} s", w.t);
        assert!(w.open);
    }
    #[test]
    fn hurry_spills_and_nothing_falls_down() {
        let mut w = Inner::new();
        let mut spilt = 0;
        for _ in 0..600 { w.step(&Hands { turn: 5. * TAU * DT, ..Default::default() }); spilt += w.ev.iter().filter(|e| **e == Say::Spill).count(); w.ev.clear(); }
        let mut c = Inner::new();
        for _ in 0..600 { c.step(&Hands { turn: 1. * TAU * DT, ..Default::default() }); c.ev.clear(); }
        println!("ten seconds: hurry {:.2}, calm {:.2}, spilt {spilt} times", w.round as f32 + w.y, c.round as f32 + c.y);
        assert!(spilt > 1 && w.round as f32 + w.y < c.round as f32 + c.y);
        // doing nothing: it waits
        let y = c.y; let r = c.round;
        for _ in 0..600 { c.step(&Hands::default()); }
        assert!(c.round == r && c.y >= y);
    }
}
