//! French display of the values sent by the backend.

mod dates;
mod moment;
mod money;
mod text;

pub use dates::{day_month, deadline, short_date, tunisian_date_time};
pub use money::{amount, line_total, percent, percent_of, price, thousandths};
pub use text::{articles, initials, order_number, orders, products};
