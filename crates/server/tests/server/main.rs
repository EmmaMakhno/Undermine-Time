//! The tests of the server (`spec/N1-protocol-server-bridge.md`, system `N-SERVER`): the cases 10
//! to 19 and 21 to 29 as far as the first version of the server builds them (see the result
//! section of `docs/tasks/PP1-13.md`). Each test reads its expected numbers from section 9 of the
//! rule file at run time. The server runs on the test transport with the test clock and the test
//! random source of section 9.

mod commands;
mod connections;
mod support;
mod ticks;
mod views;
