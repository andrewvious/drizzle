use drizzle::{Forecast, RainLevel, RainwatchError};

// TODO: hardcoded to Houston for now, maybe turn into CLI app?
const URL: &str = "https://api.open-meteo.com/v1/forecast\
    ?latitude=29.7633&longitude=-95.3633\
    &hourly=precipitation_probability&forcase_days=1";

#[tokio::main]
async fn main() -> Result<(), RainwatchError> {
    let forecast: Forecast = reqwest::get(URL).await?.json().await?;

    let next_rain = forecast
        .hourly
        .precipitation_probability
        .iter()
        .copied()
        .zip(forecast.hourly.time.iter().cloned())
        .find_map(|(prob, time)| match prob {
            40..=100 => Some(RainLevel::Heavy(prob, time)),
            10..=39 => Some(RainLevel::Light(prob, time)),
            _ => None,
        });

    match next_rain {
        Some(RainLevel::Heavy(prob, time)) => println!("Rain likely at {time} ({prob}%)"),
        Some(RainLevel::Light(prob, time)) => println!("Light rain likely at {time} ({prob}%)"),
        None => println!("No rain expected today!"),
    }

    Ok(())
}
