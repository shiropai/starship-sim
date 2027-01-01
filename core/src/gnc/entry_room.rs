//! Room for everything a guided entry puts down while it flies, made once when the
//! entry is loaded (C93; review 2027-01-02-h, section 2): nothing here ever grows. What
//! does not fit is an error, not a longer list. The sizes follow from the limits of the
//! prediction and of the plan, not from flights that were looked at.

use super::entry3d::{State3, MAX_FLIGHT_TIME, PREDICTOR_STEP};
use crate::check::InputError;
use core::cell::RefCell;
use core::fmt;
use core::ops::{Deref, DerefMut};
use std::rc::Rc;

/// Most reversals of one plan. Crossrange is at most a quarter of the way around the
/// Earth, 1.0e7 m; with the largest ratio K = 4 twelve reversals bring that to 0.6 m
/// (`Reversals::try_new`), less than any Ship flies in a guidance period.
pub const MOST_TURNS: usize = 12;
/// Most points of one prediction: its start, one for every step, the two around the
/// begin of the change of the angle of attack, and one more for every reversal.
const MOST_POINTS: usize = (MAX_FLIGHT_TIME / PREDICTOR_STEP) as usize + 3 + MOST_TURNS;
/// Most predictions kept at a time. The search for a reversal keeps the flight before
/// each of the earlier ones, the one it starts from and three trials; the guidance
/// around it the best plan so far and the one it is compared with. Seventeen seen flights
/// kept at most 10.
pub const MOST_TRACKS: usize = MOST_TURNS + 6;

/// Time [s], state and pose.
pub type Place<P> = (f64, State3, P);

/// The predictions of one flight, taken and given back.
pub struct Room<P> {
    free: RefCell<Vec<Vec<Place<P>>>>,
}

impl<P: Copy> Room<P> {
    /// Room for `tracks` predictions at a time (`MOST_TRACKS`): the only place that takes memory.
    pub fn new(tracks: usize) -> Rc<Self> {
        Rc::new(Self { free: RefCell::new((0..tracks).map(|_| Vec::with_capacity(MOST_POINTS)).collect()) })
    }

    pub(super) fn try_track(self: &Rc<Self>) -> Result<Track<P>, InputError> {
        let points = self.free.borrow_mut().pop().ok_or(InputError::OutOfDomain("room for another prediction"))?;
        Ok(Track { points, home: Rc::clone(self) })
    }

    /// How many predictions could be kept now.
    pub fn left(&self) -> usize {
        self.free.borrow().len()
    }
}

/// Where a prediction was about every second, from its start on; its place in the
/// `Room` is free again when it is dropped.
pub struct Track<P> {
    points: Vec<Place<P>>,
    home: Rc<Room<P>>,
}

impl<P: Copy> Track<P> {
    fn check_room(&self, more: usize) -> Result<(), InputError> {
        if self.points.len() + more > MOST_POINTS { Err(InputError::OutOfDomain("room for a longer prediction")) } else { Ok(()) }
    }

    pub(super) fn try_push(&mut self, x: Place<P>) -> Result<(), InputError> {
        self.check_room(1)?;
        self.points.push(x);
        Ok(())
    }

    pub(super) fn truncate(&mut self, to: usize) {
        self.points.truncate(to);
    }

    /// Puts `earlier` before the first point.
    pub(super) fn try_put_before(&mut self, earlier: &[Place<P>]) -> Result<(), InputError> {
        self.check_room(earlier.len())?;
        self.points.extend_from_slice(earlier);
        self.points.rotate_right(earlier.len());
        Ok(())
    }
}

impl<P> Drop for Track<P> {
    fn drop(&mut self) {
        let mut points = core::mem::take(&mut self.points);
        points.clear();
        self.home.free.borrow_mut().push(points);
    }
}

impl<P> Deref for Track<P> {
    type Target = [Place<P>];
    fn deref(&self) -> &Self::Target {
        &self.points
    }
}

impl<P> DerefMut for Track<P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.points
    }
}

impl<P: fmt::Debug> fmt::Debug for Track<P> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.points.fmt(f)
    }
}

/// A list of at most `N` small things, in place.
#[derive(Clone, Copy)]
pub struct Short<T, const N: usize> {
    items: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> Short<T, N> {
    pub fn try_push(&mut self, x: T) -> Result<(), InputError> {
        *self.items.get_mut(self.len).ok_or(InputError::OutOfDomain("room in a list of the guidance"))? = x;
        self.len += 1;
        Ok(())
    }

    pub fn try_from_all(all: impl IntoIterator<Item = T>) -> Result<Self, InputError> {
        let mut list = Self::default();
        all.into_iter().try_for_each(|x| list.try_push(x))?;
        Ok(list)
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}

impl<T: Copy + Default, const N: usize> Default for Short<T, N> {
    fn default() -> Self {
        Self { items: [T::default(); N], len: 0 }
    }
}

impl<T, const N: usize> Deref for Short<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.items[..self.len]
    }
}

impl<T: PartialEq, const N: usize> PartialEq for Short<T, N> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl<T: fmt::Debug, const N: usize> fmt::Debug for Short<T, N> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        (**self).fmt(f)
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a Short<T, N> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The same for what cannot be copied or has no value to begin with.
pub struct Pile<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> Default for Pile<T, N> {
    fn default() -> Self {
        Self { items: [const { None }; N], len: 0 }
    }
}

impl<T, const N: usize> Pile<T, N> {
    pub fn try_push(&mut self, x: T) -> Result<(), InputError> {
        *self.items.get_mut(self.len).ok_or(InputError::OutOfDomain("room in a list of the guidance"))? = Some(x);
        self.len += 1;
        Ok(())
    }

    pub fn try_from_all(all: impl IntoIterator<Item = T>) -> Result<Self, InputError> {
        let mut pile = Self::default();
        all.into_iter().try_for_each(|x| pile.try_push(x))?;
        Ok(pile)
    }

    pub fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        self.items[self.len].take()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> {
        self.items[..self.len].iter().flatten()
    }

    /// The one under the last.
    pub fn before_last(&self) -> Option<&T> {
        self.items[..self.len].iter().nth_back(1)?.as_ref()
    }

    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.items[..self.len].last_mut()?.as_mut()
    }
}

/// Times of reversals [s].
pub type Moments = Short<f64, MOST_TURNS>;

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra::Vector3;

    fn place(t: f64) -> Place<u8> {
        (t, State3 { r: Vector3::zeros(), v: Vector3::zeros() }, 0)
    }

    #[test]
    fn a_full_list_is_an_error_and_keeps_what_it_has() {
        let mut list = Short::<f64, 2>::try_from_all([1.0, 2.0]).unwrap();
        assert!(list.try_push(3.0).is_err() && *list == [1.0, 2.0]);
        assert!(Short::<f64, 2>::try_from_all([1.0; 3]).is_err());
        let mut pile = Pile::<f64, 2>::try_from_all([1.0, 2.0]).unwrap();
        assert!(pile.try_push(3.0).is_err() && pile.iter().eq(&[1.0, 2.0]));
        assert_eq!(pile.before_last(), Some(&1.0));
        assert_eq!((pile.pop(), pile.pop(), pile.pop(), pile.len()), (Some(2.0), Some(1.0), None, 0));
    }

    #[test]
    fn a_prediction_gives_its_place_back_and_never_grows() {
        let room = Room::<u8>::new(1);
        let mut track = room.try_track().unwrap();
        assert!(room.try_track().is_err(), "only one at a time");
        let begin = track.points.as_ptr();
        (0..MOST_POINTS).for_each(|i| track.try_push(place(i as f64)).unwrap());
        assert!(track.try_push(place(0.0)).is_err() && track.try_put_before(&[place(0.0)]).is_err());
        assert_eq!((track.points.as_ptr(), track.len()), (begin, MOST_POINTS));
        drop(track);
        let mut again = room.try_track().unwrap();
        assert!(again.is_empty() && again.points.as_ptr() == begin);
        again.try_push(place(3.0)).unwrap();
        again.try_put_before(&[place(1.0), place(2.0)]).unwrap();
        assert!(again.iter().map(|x| x.0).eq([1.0, 2.0, 3.0]));
    }
}
