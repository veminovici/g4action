#!/bin/bash

# Test script for GPT Action Weather API
echo "Testing GPT Action Weather API"
echo "=============================="

# Start the server in the background
echo "Starting server..."
cargo run &
SERVER_PID=$!

# Wait for server to start
sleep 3

echo ""
echo "Testing endpoints:"
echo ""

# Test health endpoint
echo "1. Health check:"
curl -s "http://localhost:3030/health"
echo -e "\n"

# Test weather endpoint with Fahrenheit
echo "2. Weather in San Francisco (Fahrenheit):"
curl -s "http://localhost:3030/weather?location=San%20Francisco,CA&unit=fahrenheit" | jq .
echo ""

# Test weather endpoint with Celsius
echo "3. Weather in London (Celsius):"
curl -s "http://localhost:3030/weather?location=London,UK&unit=celsius" | jq .
echo ""

# Test weather endpoint with default unit
echo "4. Weather in Tokyo (default unit):"
curl -s "http://localhost:3030/weather?location=Tokyo,Japan" | jq .
echo ""

# Test error handling - missing location
echo "5. Error handling - missing location:"
curl -s "http://localhost:3030/weather" | jq .
echo ""

# Test error handling - invalid unit
echo "6. Error handling - invalid unit:"
curl -s "http://localhost:3030/weather?location=Paris&unit=kelvin" | jq .
echo ""

# Test OpenAPI schema
echo "7. OpenAPI schema:"
curl -s "http://localhost:3030/openapi.yaml" | head -20
echo ""

echo "Tests completed!"
echo "Stopping server..."

# Stop the server
kill $SERVER_PID
wait $SERVER_PID 2>/dev/null

echo "Server stopped."
