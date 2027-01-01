//! The past of a planet as a film: age after age of it, and the land going evenly from each to the next, up to today.
//!
//! A ball for every age is made before it begins, on a thread of its own, and the page says how far that has come. In between no
//! ball is made from the planet: each picture lies between two of them ([`ball::between`]), which takes thousandths of a second.

use base::*;
use planet::Planet;
use scene::ball::{self, Ball, BallLayer};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// So long an age takes: long enough to read what happened in it.
const AGE_S: f32 = 3.0;
/// The part of that in which the land changes. Then it rests until the next begins.
const MOVES: f64 = 0.8;

/// What the balls of a film were made for. When any of it changes they are made anew.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cast { pub planet: usize, pub layer: BallLayer, pub heights: f32, pub flat: bool }

pub(crate) struct AgesFilm {
    pub of: Cast,
    balls: Vec<Arc<Ball>>,
    coming: Option<Receiver<Ball>>,
    /// How many there will be: one for each age, and today.
    all: usize,
    /// How far it has come, in ages from the first. Below nought the first stands still for as long as any other takes.
    at: f32,
}

impl AgesFilm {
    /// `from` is how far the past has come when it begins.
    pub fn begin(planet: &Arc<Planet>, of: Cast, from: f32) -> AgesFilm {
        let (to, coming) = channel();
        let (planet, all) = (planet.clone(), planet.ages.len() + 1);
        std::thread::spawn(move || {
            for n in 0..all {
                // Nobody may be waiting for it any more.
                if to.send(ball::ball(&planet, (n + 1 < all).then_some(n), of.layer, of.heights, of.flat, 6.0, None)).is_err() { return; }
            }
        });
        AgesFilm { of, balls: Vec::with_capacity(all), coming: Some(coming), all, at: from }
    }
    /// How many of its pictures are there, and of how many, while it is being made.
    pub fn being_made(&self) -> Option<(usize, usize)> { self.coming.is_some().then_some((self.balls.len(), self.all)) }
    /// How far it has come, in ages from the first. The last stop is today.
    pub fn at(&self) -> f32 { self.at.max(0.0) }
    /// The age that is on its way, from the first. What happened in it is what one reads.
    pub fn age(&self) -> usize { (self.at.max(0.0).ceil() as usize).min(self.all.saturating_sub(2)) }

    /// Goes on by so many seconds. Gives the next picture if there is a new one, and whether that is the last.
    pub fn go_on(&mut self, seconds: f32) -> Option<(Arc<Ball>, bool)> {
        if let Some(coming) = &self.coming {
            loop {
                match coming.try_recv() {
                    Ok(ball) => self.balls.push(Arc::new(ball)),
                    Err(TryRecvError::Empty) => return None,
                    Err(TryRecvError::Disconnected) => break,
                }
            }
            self.coming = None;
        } else {
            self.at += seconds / AGE_S;
        }
        let last = self.balls.len().checked_sub(1)?;
        if self.at >= last as f32 { return Some((self.balls[last].clone(), true)); }
        let n = self.at() as usize;
        let share = maths::ease(0.0, MOVES, f64::from(self.at() - n as f32)) as f32;
        let (from, to) = (&self.balls[n], &self.balls[n + 1]);
        // Today stands on a finer net than the ages, and comes all at once.
        let picture = match share { 0.0 => from.clone(), 1.0 => to.clone(), _ => ball::between(from, to, share).map_or_else(|| from.clone(), Arc::new) };
        Some((picture, false))
    }
}
