use serde;

#[derive(Debug, serde::Deserialize)]
pub struct Forecast {
    pub hourly: Hourly,
}

#[derive(Debug, serde::Deserialize)]
pub struct Hourly {
    pub time: Vec<String>,
    pub precipitation_probability: Vec<u8>,
}

#[derive(Debug)]
pub enum RainLevel {
    Heavy(u8, String),
    Light(u8, String),
}

#[derive(Debug)]
pub enum RainwatchError {
    Http(reqwest::Error),
    NoData,
}

impl std::fmt::Display for RainwatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RainwatchError::Http(err) => write!(f, "HTTP error: {err}"),
            RainwatchError::NoData => write!(f, "No forecast data returned"),
        }
    }
}

impl From<reqwest::Error> for RainwatchError {
    fn from(err: reqwest::Error) -> Self {
        RainwatchError::Http(err)
    }
}
