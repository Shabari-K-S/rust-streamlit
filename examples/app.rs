use rust_streamlit::StreamlitApp;

#[tokio::main]
async fn main() {
    let mut app = StreamlitApp::new("My Data App 📊");
    
    app.title("Welcome to My App");
    app.badge("New", Some("blue"));
    app.badge("Beta", Some("green"));
    app.markdown("This is **bold** and this is *italic* text with `code`.");
    app.divider();
    
    app.header("Text Examples");
    app.subheader("Different text styles");
    app.text("This is preformatted text\nWith multiple lines");
    app.caption("This is a small caption text");
    app.divider();
    
    app.header("Code Example");
    app.code(r#"
fn main() {
    println!(\"Hello Rust!\");
}"#, Some("rust"));
    app.divider();
    
    app.header("LaTeX Math");
    app.latex(r"\int_0^\infty x^2 dx");
    app.divider();
    
    app.header("Input Section");
    app.number_input("Enter a number", 10.0);
    app.slider("Select range", 0.0, 100.0, 50.0);
    app.text_input("Your name", "World");
    app.button("Calculate");
    
    app.on_calculate(|values| {
        let mut results = Vec::new();
        
        if let Some(num_str) = values.get("input_0") {
            if let Ok(num) = num_str.parse::<f64>() {
                results.push(("Doubled".to_string(), (num * 2.0).to_string()));
                results.push(("Squared".to_string(), (num * num).to_string()));
            }
        }
        
        if let Some(name) = values.get("input_2") {
            results.push(("Greeting".to_string(), format!("Hello, {}!", name)));
        }
        
        results
    });

    app.run(3000).await;
}
