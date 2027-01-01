//! What each order of the player does to the played history.
//!
//! An edit is made on the next day to come. One made on an earlier day begins a second
//! history there, and the first is kept: the later edits go along switched off, because they
//! have not happened yet. Taking an edit back, and switching one off or on, stays within
//! the history, which is lived again from the kept year before that day.

use crate::beside::Ask;
use crate::inside::lock;
use crate::course::{self, Without};
use crate::life::{Doing, Life, sheet};
use crate::{History, HistoryId, HistoryWhat, Order};
use base::*;
use board::{Edit, EditWhat};
use std::sync::atomic::Ordering;

impl Life {
    pub(crate) fn hear(&mut self) {
        let orders = std::mem::take(&mut *lock(&self.inside.orders));
        for order in orders { self.obey(order); }
    }

    fn obey(&mut self, order: Order) {
        // Without a region there is nothing to play or to change.
        if self.line.is_none() && !matches!(order, Order::Note(_)) {
            self.inside.turning.store(false, Ordering::Relaxed);
            return;
        }
        match order {
            Order::Play(speed) => {
                if self.line.as_ref().is_some_and(|l| l.broken) && !self.looks_back() { return; }
                // Coming from the past or from a rest, the days are counted anew.
                if self.doing != Doing::Play(speed) { self.start_the_clock(); }
                self.doing = Doing::Play(speed);
                self.resume = None;
            }
            Order::Pause => self.pause(),
            Order::RunTo(day) => {
                if day <= self.present() {
                    self.inside.look_at(Some(day));
                    self.turned();
                } else {
                    self.return_to_the_present();
                    self.doing = Doing::RunTo(day);
                }
            }
            Order::Edit(what) => self.edit(None, what),
            Order::EditOn(day, what) => self.edit(Some(day), what),
            Order::Undo => self.undo(),
            Order::Switch { edits, off } => self.switch(&edits, off),
            // The day itself was turned to when the order was given (`player::order`).
            Order::LookAt(_) => self.turned(),
            Order::LiveOnFrom(day) => {
                // One act can make several changes in an earlier year, and asks for this before
                // each of them. All of them belong into the one history that the first began.
                let begun = self.inside.history(self.inside.played()).and_then(|h| h.from).is_some_and(|f| f.1 == day);
                // It is still on its way to that very day.
                if begun && self.again.is_some_and(|a| a.turns && a.to == day) { return; }
                // It has come there, while whoever asks still saw the old one.
                let there = begun && self.again.is_none() && !self.looks_back();
                if !there && day < self.inside.end_of(self.inside.on_show()).unwrap_or(self.inside.first_day()) {
                    self.part(day);
                    self.doing = Doing::Rest;
                    self.resume = None;
                } else {
                    self.return_to_the_present();
                }
                sheet(&self.inside);
            }
            Order::Compare { since, coins } => self.compare(since, coins),
            Order::StopComparing => {
                self.stop_comparing();
                sheet(&self.inside);
            }
            Order::Follow(id) => self.follow(id),
            Order::Note(note) => {
                self.inside.change_game(|g| g.notes.push(note));
                sheet(&self.inside);
            }
            Order::SaveNow => self.keep(),
        }
    }

    /// The player has turned to an earlier day, and the present stands still; or they have
    /// come back, and what was going on goes on.
    fn turned(&mut self) {
        if self.looks_back() {
            let doing = std::mem::replace(&mut self.doing, Doing::Rest);
            self.resume.get_or_insert(doing);
        } else if let Some(doing) = self.resume.take() {
            self.doing = doing;
            self.start_the_clock();
        }
    }

    fn return_to_the_present(&mut self) {
        self.inside.turning.store(false, Ordering::Relaxed);
        self.inside.look_at(None);
        self.resume = None;
        self.start_the_clock();
    }

    fn pause(&mut self) {
        let was = std::mem::replace(&mut self.doing, Doing::Rest);
        if self.resume.is_some() { self.resume = Some(Doing::Rest); }
        // Years that are being lived again stop where they are, and that is the present
        // from now on. A new history first has to come to the day it begins on.
        if self.again.is_some_and(|a| !a.turns) {
            self.no_longer_on_the_way();
            self.show();
        } else if was != Doing::Rest && self.again.is_none() && !self.looks_back() {
            // Whoever stops in the middle of a month sees that day, on the land and in every figure. That it has stopped is said before.
            self.tell();
            self.show();
        }
        sheet(&self.inside);
    }

    // ------------------------------------------------------------------------- changing the world

    fn edit(&mut self, on: Option<Day>, what: EditWhat) {
        let looking = lock(&self.inside.looking).day;
        let day = on.or(looking.map(|d| d + 1)).unwrap_or(self.present() + 1).max(self.inside.first_day());
        if day <= self.present() {
            self.part(day - 1);
            self.resume = None;
            self.doing = Doing::Rest;
        } else if self.inside.on_show() != self.inside.played() && self.again.is_none() {
            // The change is made in the played history; let the player see it there.
            self.inside.turn_to(self.inside.played());
        }
        let played = self.inside.played();
        self.inside.change_game(|g| {
            if let Some(h) = g.histories.iter_mut().find(|h| h.id == played) { h.edits.push(Edit { day, what, off: false }); }
        });
        let history = self.inside.history(played);
        let broken = self.line.as_ref().is_some_and(|l| l.broken);
        if let (Some(line), Some(h)) = (&mut self.line, &history) { line.history = h.clone(); }
        // A world that has stopped is fetched again, to try that day with the change.
        if broken && let Some(h) = history { self.go(h, self.present(), false); }
        // Whoever changes something at rest wants to see it: the day is lived.
        if self.doing == Doing::Rest && day == self.present() + 1 { self.doing = Doing::RunTo(day); }
        sheet(&self.inside);
    }

    /// Takes the last edit off the list, unless it is switched off already.
    fn undo(&mut self) {
        match course::without_the_last(&self.inside) {
            None => {}
            Some(Without { now, day, back_to: None }) => self.changed(now, day),
            // The player stands again where they stood before.
            Some(Without { now, back_to: Some((from, last)), .. }) => {
                self.forget(now.id, from);
                self.inside.look_at(Some(last));
                if self.looks_back() { self.resume = Some(Doing::Rest); }
                sheet(&self.inside);
            }
        }
    }

    fn switch(&mut self, edits: &[usize], off: bool) {
        let Some(mut now) = self.inside.history(self.inside.played()) else { return };
        let mut first: Option<Day> = None;
        for at in edits {
            let Some(e) = now.edits.get_mut(*at).filter(|e| e.off != off) else { continue };
            e.off = off;
            first = Some(first.map_or(e.day, |d| d.min(e.day)));
        }
        if let Some(day) = first { self.changed(now, day); }
    }

    /// The played history has other edits from a day on. If that day has passed, the years
    /// since are lived again.
    fn changed(&mut self, now: History, day: Day) {
        let present = self.present();
        let compared = lock(&self.inside.standing).compared_since;
        let coins = self.inside.game().histories.iter().filter(|h| h.what == HistoryWhat::Coin).count() as u32;
        let id = now.id;
        self.inside.change_game(|g| {
            if let Some(h) = g.histories.iter_mut().find(|h| h.id == id) { *h = now.clone(); }
        });
        let turns = self.again.is_some_and(|a| a.turns);
        if let Some(line) = &mut self.line {
            if day > line.lived && !line.broken {
                line.history = now;
            } else {
                // What was written of the old course is put by, for the years before the
                // change and in case it comes back.
                if line.settle().is_some() { self.inside.remember(id); }
                self.go(now, present, turns);
            }
        }
        // The compared histories share the days before they part, so they change as well.
        if let Some(since) = compared.filter(|s| day < *s) { self.compare(since, coins); }
        sheet(&self.inside);
    }

    /// Begins a new played history that shares the days of the one on show up to `last`.
    fn part(&mut self, last: Day) {
        let base = self.inside.on_show();
        let Some(old) = self.inside.history(base) else { return };
        self.keep_the_old();
        let new = old.part(course::next_id(&self.inside.game()), last.max(self.inside.first_day() - 1), HistoryWhat::Played);
        let compared = lock(&self.inside.standing).compared_since;
        if compared.is_some_and(|since| last < since) { self.stop_comparing(); }
        self.inside.change_game(|g| g.histories.push(new.clone()));
        self.inside.list_histories();
        lock(&self.inside.standing).played = new.id;
        self.go(new, last, true);
    }

    /// Before the player leaves a history it is kept as it stands.
    fn keep_the_old(&mut self) {
        if self.moved { self.keep(); }
    }

    /// Drops the played history and goes back to the one it came from.
    fn forget(&mut self, id: HistoryId, to: HistoryId) {
        self.inside.change_game(|g| g.histories.retain(|h| h.id != id));
        let compared = lock(&self.inside.standing).compared_since;
        self.change_to(to);
        self.inside.remember(id);
        self.inside.drop_from_show(id);
        self.inside.list_histories();
        // If the last days of the other have to be lived again, it is not on show yet, and
        // nothing can stand in its place any more.
        if self.inside.on_show() == id { self.inside.turn_to(to); }
        if compared.is_some() { self.stop_comparing(); }
    }

    /// Takes up another played history where it was left.
    fn change_to(&mut self, id: HistoryId) {
        let Some(history) = self.inside.history(id) else { return };
        let end = self.inside.end_of(id).unwrap_or(self.inside.first_day());
        self.doing = Doing::Rest;
        self.resume = None;
        lock(&self.inside.standing).played = id;
        self.go(history, end, true);
    }

    // ------------------------------------------------------------------------- several histories

    fn follow(&mut self, id: HistoryId) {
        let Some(history) = self.inside.history(id) else { return };
        if id == self.inside.played() || history.what != HistoryWhat::Played { return self.inside.turn_to(id); }
        self.keep_the_old();
        self.change_to(id);
        sheet(&self.inside);
    }

    /// Plays the region without the edits since a day, and so many more in which one coin
    /// was moved on that day.
    fn compare(&mut self, since: Day, coins: u32) {
        self.stop_comparing();
        let Some(played) = self.inside.history(self.inside.played()) else { return };
        let since = since.max(self.inside.first_day()).min(self.present() + 1);
        let game = self.inside.game();
        let first = course::next_id(&game).0;
        let without = played.without_since(HistoryId(first), since);
        let mut beside = vec![without.clone()];
        beside.extend((0..coins).map(|n| without.with_a_coin(HistoryId(first + 1 + n), since, n, game.beginning.seed)));
        self.inside.change_game(|g| g.histories.extend(beside.iter().cloned()));
        self.inside.list_histories();
        lock(&self.inside.standing).compared_since = Some(since);
        // What was lived until today is of use to them, so it is written down first.
        if let Some(line) = &mut self.line { line.settle(); }
        self.ask_beside(Ask::Begin(beside));
        sheet(&self.inside);
    }

    fn stop_comparing(&mut self) {
        let beside: Vec<HistoryId> = self.inside.game().histories.iter().filter(|h| h.what != HistoryWhat::Played).map(|h| h.id).collect();
        if beside.is_empty() { return; }
        if beside.contains(&self.inside.on_show()) { self.inside.turn_to(self.inside.played()); }
        self.inside.change_game(|g| g.histories.retain(|h| h.what == HistoryWhat::Played));
        self.inside.list_histories();
        lock(&self.inside.standing).compared_since = None;
        lock(&self.inside.shades).clear();
        self.ask_beside(Ask::Stop);
    }
}
