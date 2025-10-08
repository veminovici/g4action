use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use warp::http::StatusCode;
use warp::Filter;

#[derive(Serialize, Deserialize, Debug)]
struct WeatherResponse {
    location: String,
    temperature: f64,
    unit: String,
    condition: String,
    humidity: u8,
    wind_speed: f64,
    timestamp: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct ErrorResponse {
    error: String,
    code: String,
}

#[derive(Deserialize)]
struct WeatherQuery {
    location: String,
    unit: Option<String>,
}

// Mock weather data - in a real implementation, this would call an actual weather API
fn get_mock_weather_data(location: &str, unit: &str) -> WeatherResponse {
    let conditions = ["sunny", "cloudy", "rainy", "snowy", "foggy"];
    let condition = conditions[location.len() % conditions.len()];
    
    let base_temp = 20.0; // Base temperature in Celsius
    let temp_variation = (location.len() as f64) * 2.0;
    let temp_celsius = base_temp + temp_variation;
    
    let temperature = match unit {
        "fahrenheit" => (temp_celsius * 9.0 / 5.0) + 32.0,
        _ => temp_celsius,
    };
    
    WeatherResponse {
        location: location.to_string(),
        temperature: (temperature * 10.0).round() / 10.0, // Round to 1 decimal place
        unit: unit.to_string(),
        condition: condition.to_string(),
        humidity: (50 + (location.len() * 3) as u8) % 100,
        wind_speed: (location.len() as f64) * 1.5,
        timestamp: chrono::Utc::now().to_rfc3339(),
    }
}

async fn get_weather(query: WeatherQuery) -> Result<impl warp::Reply, Infallible> {
    // Validate location parameter
    if query.location.trim().is_empty() {
        let error = ErrorResponse {
            error: "Location parameter is required and cannot be empty".to_string(),
            code: "MISSING_LOCATION".to_string(),
        };
        return Ok(warp::reply::with_status(
            warp::reply::json(&error),
            StatusCode::BAD_REQUEST,
        ));
    }

    // Validate unit parameter
    let unit = query.unit.unwrap_or_else(|| "fahrenheit".to_string());
    if unit != "celsius" && unit != "fahrenheit" {
        let error = ErrorResponse {
            error: "Unit must be either 'celsius' or 'fahrenheit'".to_string(),
            code: "INVALID_UNIT".to_string(),
        };
        return Ok(warp::reply::with_status(
            warp::reply::json(&error),
            StatusCode::BAD_REQUEST,
        ));
    }

    // Get weather data
    let weather = get_mock_weather_data(&query.location, &unit);
    
    Ok(warp::reply::with_status(
        warp::reply::json(&weather),
        StatusCode::OK,
    ))
}


#[tokio::main]
async fn main() {
    println!("Starting GPT Action Weather API server on http://localhost:3030");
    
    // CORS filter
    let cors = warp::cors()
        .allow_any_origin()
        .allow_headers(vec!["content-type", "authorization"])
        .allow_methods(vec!["GET", "POST", "OPTIONS"]);

    // Weather endpoint
    let weather_route = warp::path("weather")
        .and(warp::get())
        .and(warp::query::<WeatherQuery>())
        .and_then(get_weather)
        .with(cors);

    // Health check endpoint
    let health_route = warp::path("health")
        .and(warp::get())
        .map(|| "OK");

    // OpenAPI schema endpoint
    let openapi_route = warp::path("openapi.yaml")
        .and(warp::get())
        .map(|| {
            include_str!("../openapi.yaml")
        });

    let routes = weather_route
        .or(health_route)
        .or(openapi_route)
        .with(warp::log("gpt-action-weather"));

    println!("Available endpoints:");
    println!("  GET  /weather?location=<city>&unit=<celsius|fahrenheit>");
    println!("  GET  /health");
    println!("  GET  /openapi.yaml");
    println!("\nExample requests:");
    println!("  curl 'http://localhost:3030/weather?location=San%20Francisco,CA&unit=fahrenheit'");
    println!("  curl 'http://localhost:3030/weather?location=London,UK&unit=celsius'");

    warp::serve(routes)
        .run(([127, 0, 0, 1], 3030))
        .await;
}
