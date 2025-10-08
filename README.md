# GPT Action Weather API Example

This Rust project implements a weather API that can be used as a GPT action, following the example from OpenAI's documentation on [Getting Started with Actions](https://platform.openai.com/docs/actions/getting-started).

## Overview

This project demonstrates how to create a web API that can be integrated with GPT models as an action. The API provides weather information for any location and can be used by GPT to answer weather-related questions.

## Features

- **Weather API Endpoint**: Get current weather information for any location
- **OpenAPI Schema**: Complete OpenAPI 3.0 specification for GPT integration
- **CORS Support**: Configured for cross-origin requests
- **Error Handling**: Comprehensive error responses with proper HTTP status codes
- **Mock Data**: Generates realistic weather data for demonstration purposes

## Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs/))
- Cargo (comes with Rust)

## Quick Start

1. **Clone and build the project:**
   ```bash
   git clone <your-repo-url>
   cd gpt-action-example
   cargo build
   ```

2. **Run the server:**
   ```bash
   cargo run
   ```

3. **Test the API:**
   ```bash
   # Get weather in Fahrenheit
   curl "http://localhost:3030/weather?location=San%20Francisco,CA&unit=fahrenheit"
   
   # Get weather in Celsius
   curl "http://localhost:3030/weather?location=London,UK&unit=celsius"
   
   # Health check
   curl "http://localhost:3030/health"
   
   # Get OpenAPI schema
   curl "http://localhost:3030/openapi.yaml"
   ```

## API Endpoints

### GET /weather

Get current weather information for a specific location.

**Parameters:**
- `location` (required): The city and state/country (e.g., "San Francisco, CA")
- `unit` (optional): Temperature unit - "celsius" or "fahrenheit" (default: "fahrenheit")

**Example Response:**
```json
{
  "location": "San Francisco, CA",
  "temperature": 68.0,
  "unit": "fahrenheit",
  "condition": "sunny",
  "humidity": 65,
  "wind_speed": 12.0,
  "timestamp": "2024-01-15T10:30:00Z"
}
```

### GET /health

Health check endpoint that returns "OK".

### GET /openapi.yaml

Returns the OpenAPI 3.0 specification for the API.

## Integration with GPT

To use this API as a GPT action:

1. **Deploy the API**: Host this API on a public server (e.g., using services like Heroku, Railway, or AWS)

2. **Configure in OpenAI Platform**:
   - Go to the OpenAI Platform
   - Create a new GPT or edit an existing one
   - Add an action and provide the URL to your deployed API
   - The OpenAPI schema will be automatically loaded from `/openapi.yaml`

3. **Test the Integration**:
   - Ask your GPT questions like "What's the weather in New York?" or "How hot is it in Tokyo in Celsius?"
   - The GPT will use your API to fetch weather data and provide accurate responses

## Project Structure

```
gpt-action-example/
├── Cargo.toml          # Rust dependencies and project configuration
├── openapi.yaml        # OpenAPI 3.0 specification
├── README.md           # This file
└── src/
    └── main.rs         # Main application code
```

## Dependencies

- **tokio**: Async runtime for Rust
- **warp**: Lightweight web framework
- **serde**: Serialization/deserialization framework
- **serde_json**: JSON support for serde
- **chrono**: Date and time handling
- **uuid**: UUID generation (for future enhancements)

## Development

### Running in Development Mode

```bash
cargo run
```

The server will start on `http://localhost:3030`.

### Building for Production

```bash
cargo build --release
```

The binary will be created in `target/release/gpt-action-example`.

### Adding Real Weather Data

Currently, the API uses mock data. To integrate with a real weather service:

1. Add an HTTP client dependency (e.g., `reqwest`)
2. Replace the `get_mock_weather_data` function with actual API calls
3. Add API key configuration
4. Implement proper error handling for external API failures

Example with OpenWeatherMap:
```rust
// Add to Cargo.toml
reqwest = { version = "0.11", features = ["json"] }

// Replace mock function
async fn get_real_weather_data(location: &str, unit: &str) -> Result<WeatherResponse, Box<dyn std::error::Error>> {
    let api_key = std::env::var("OPENWEATHER_API_KEY")?;
    let url = format!(
        "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units={}",
        location,
        api_key,
        if unit == "celsius" { "metric" } else { "imperial" }
    );
    
    let response = reqwest::get(&url).await?;
    let weather_data: serde_json::Value = response.json().await?;
    
    // Parse and return WeatherResponse
    // ...
}
```

## Error Handling

The API includes comprehensive error handling:

- **400 Bad Request**: Invalid parameters (missing location, invalid unit)
- **500 Internal Server Error**: Server-side errors

Error responses follow this format:
```json
{
  "error": "Description of the error",
  "code": "ERROR_CODE"
}
```

## CORS Configuration

The API is configured to allow cross-origin requests from any origin, which is necessary for GPT integration.

## License

This project is open source and available under the MIT License.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Support

For questions or issues, please open an issue in the GitHub repository.
