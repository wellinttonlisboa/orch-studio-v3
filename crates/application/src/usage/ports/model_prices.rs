//! [`ModelPrices`].

use domain::ModelPrice;

/// Prices of the APIs, as they were on a day.
pub trait ModelPrices: Send + Sync {
    /// Price of a model by the name that a CLI gives it. None when it is not known.
    fn price_of(&self, model: &str) -> Option<ModelPrice>;

    /// The day of the prices, as `YYYY-MM-DD`.
    fn taken_on(&self) -> &str;
}
