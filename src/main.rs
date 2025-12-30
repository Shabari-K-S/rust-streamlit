use axum::{
    routing::get,
    Router,
    response::Html,
    extract::Query,
    Json,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Deserialize)]
struct CalculateParams {
    value: f64,
}

#[derive(Serialize)]
struct CalculateResponse {
    result: f64,
}

#[tokio::main]
async fn main() {
    // Build our application with routes
    let app = Router::new()
        .route("/", get(home_page))
        .route("/api/calculate", get(calculate));

    // Run the server (new Axum 0.7 syntax)
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running on http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap();
    
    axum::serve(listener, app)
        .await
        .unwrap();
}

// Home page handler
async fn home_page() -> Html<&'static str> {
    Html(r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>Rust Data App</title>
            <style>
                body { font-family: Arial; max-width: 800px; margin: 50px auto; }
                .widget { margin: 20px 0; }
                input, button { padding: 10px; margin: 5px; }
            </style>
        </head>
        <body>
            <h1>My Rust Data App</h1>
            <div class="widget">
                <label>Enter a value:</label>
                <input type="number" id="value" value="10">
                <button onclick="calculate()">Calculate</button>
            </div>
            <div id="result"></div>
            
            <script>
                async function calculate() {
                    const value = document.getElementById('value').value;
                    const response = await fetch('/api/calculate?value=' + value);
                    const data = await response.json();
                    document.getElementById('result').innerHTML = 
                        '<h2>Result: ' + data.result + '</h2>';
                }
            </script>
        </body>
        </html>
    "#)
}

// API endpoint for calculations
async fn calculate(Query(params): Query<CalculateParams>) -> Json<CalculateResponse> {
    // Your data processing logic here
    let result = params.value * 2.0;
    Json(CalculateResponse { result })
}
