//! Kinds of things (F-STATE.010 to F-STATE.012): the state values whose owner is a thing of one
//! kind, which a rule names in its declaration when it creates or removes such a thing
//! (F-STATE.015).
//!
//! A kind of thing is a type that implements [`ThingKind`]; its [`ThingKind::Values`] is a tuple
//! of the state values of a thing of that kind, such as `(A,)` or `(A, B)`. A rule that creates
//! a thing gives one value for each of them, and the thing then holds exactly these state entries
//! until it is removed: the world state changes the value of a thing and never adds an entry to a
//! thing that exists. A rule that removes a thing removes each of them. So the declaration of a
//! rule that creates or removes a thing names each state value of its kind for changing
//! ([`ChangesAll`]), and the compiler rejects a rule whose declaration lacks one.

use crate::num::Whole;

use super::declaration::{Changes, Declaration};
use super::store::World;
use super::value::{Declared, Owner, OwnerKind, Part, StateValue};

/// A kind of thing (F-STATE.011): its state values, each a state value of the reversible state
/// whose owner is a thing.
pub trait ThingKind: 'static {
    /// The state values of a thing of this kind, as a tuple of their types.
    type Values: ThingValues;
}

mod sealed {
    /// Only the tuples of this module are lists of the state values of a kind of thing.
    pub trait Sealed {}
}

/// A tuple of state values, the state values of a kind of thing. The tuples of one to eight state
/// values implement it, and no other type can.
pub trait ThingValues: sealed::Sealed + 'static {
    /// The names and the parts of the state values.
    const DECLARED: &'static [Declared];
    /// The values of the state entries of one thing: a tuple with one value for each state value.
    type Data;

    /// Adds the state entries of the thing that is created (F-STATE.010).
    fn add(data: Self::Data, thing: &mut new::NewThing<'_>);
}

pub(super) mod new {
    use super::{Owner, OwnerKind, Part, StateValue, Whole, World};

    /// A thing that is created: the world state and the identifier of the thing. No function
    /// outside the state module can make one, so only [`World`] adds the state entries of a new
    /// thing.
    pub struct NewThing<'w> {
        pub(in crate::state) world: &'w mut World,
        pub(in crate::state) identifier: Whole,
    }

    impl NewThing<'_> {
        /// Adds the state entry of `V` whose owner is the thing, with the value `data`, if `V` is a
        /// value of the reversible state whose owner is a thing and the world state holds `V`.
        /// Rule: F-STATE.010
        pub fn add<V: StateValue>(&mut self, data: V::Data) {
            if V::OWNER == OwnerKind::Thing && V::PART == Part::Reversible {
                self.world
                    .add_thing_entry::<V>(Owner::Thing(self.identifier), data);
            }
        }
    }
}

/// The declaration names every state value of the tuple `L` for changing (F-STATE.015).
pub trait ChangesAll<L: ThingValues>: Declaration {}

/// Implements [`ThingValues`] and [`ChangesAll`] for the tuples of the given state values.
macro_rules! thing_values {
    ($(($($value:ident . $index:tt),+)),+ $(,)?) => {$(
        impl<$($value: StateValue),+> sealed::Sealed for ($($value,)+) {}

        impl<$($value: StateValue),+> ThingValues for ($($value,)+) {
            const DECLARED: &'static [Declared] = &[$(Declared::of::<$value>()),+];
            type Data = ($($value::Data,)+);

            /// Rule: F-STATE.010
            fn add(data: Self::Data, thing: &mut new::NewThing<'_>) {
                $(thing.add::<$value>(data.$index);)+
            }
        }

        impl<D: Declaration $(+ Changes<$value>)+, $($value: StateValue),+>
            ChangesAll<($($value,)+)> for D {}
    )+};
}

thing_values!(
    (A.0),
    (A.0, B.1),
    (A.0, B.1, C.2),
    (A.0, B.1, C.2, E.3),
    (A.0, B.1, C.2, E.3, F.4),
    (A.0, B.1, C.2, E.3, F.4, G.5),
    (A.0, B.1, C.2, E.3, F.4, G.5, H.6),
    (A.0, B.1, C.2, E.3, F.4, G.5, H.6, I.7),
);

/// True if `values` names a value called `name`.
pub(super) fn names(values: &[Declared], name: &str) -> bool {
    values.iter().any(|value| value.name == name)
}
