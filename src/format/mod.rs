//! French display of the values sent by the backend.

mod age;
mod dates;
mod figures;
mod moment;
mod money;
mod text;

pub use age::{age, late_by};
pub use dates::{
    day_from, day_month, days_until, deadline, short_date, short_day, stamp, time,
    tunisian_date_time, tunisian_day, tunisian_iso_day,
};
pub use figures::{change, grouped_amount, share};
pub use moment::{month_name, short_month_name as short_month};
pub use money::{amount, line_total, percent, percent_of, price, thousandths};
pub use text::{articles, initials, order_number, orders, products};
