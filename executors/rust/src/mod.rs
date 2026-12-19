mod compat;
mod try_or_return_error;

pub mod collator;
// The currency formatter constructors used here exist from ICU4X 2.4.
#[cfg(not(any(
    ver = "1.3",
    ver = "1.4",
    ver = "1.5",
    ver = "2.0-beta1",
    ver = "2.0-beta2",
    ver = "2.0",
    ver = "2.1",
    ver = "2.2",
    ver = "2.3"
)))]
pub mod currencyfmt;
pub mod decimalfmt;
pub mod displaynames;
pub mod likelysubtags;
pub mod listfmt;
pub mod localenames;
pub mod numberfmt;
pub mod pluralrules;
pub mod relativedatetime_fmt;
#[cfg(not(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1")))]
pub mod segmenter;

#[cfg(any(ver = "1.3", ver = "1.4", ver = "1.5"))]
#[path = "datetime_1.rs"]
pub mod datetimefmt;

#[cfg(ver = "2.0-beta1")]
#[path = "datetime_2_beta1.rs"]
pub mod datetimefmt;

#[cfg(not(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1")))]
#[path = "datetime_2_beta2.rs"]
pub mod datetimefmt;

use try_or_return_error::try_or_return_error;
