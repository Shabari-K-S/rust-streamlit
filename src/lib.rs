use axum::{
    routing::{get, get_service},
    Router,
    response::Html,
    extract::Query,
    Json,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use tower_http::services::ServeDir;

#[derive(Deserialize)]
pub struct Params {
    pub values: String,
}

type ComputeFn = Arc<dyn Fn(HashMap<String, String>) -> Vec<(String, String)> + Send + Sync>;

pub struct StreamlitApp {
    title: String,
    elements: Vec<Element>,
    compute_fn: Option<ComputeFn>,
}

pub enum Element {
    Title(String),
    Header(String),
    Subheader(String),
    Markdown(String),
    Text(String),
    Caption(String),
    Code { code: String, language: Option<String> },
    Latex(String),
    Divider,
    Badge { text: String, color: Option<String> },
    Html(String),
    NumberInput { id: String, label: String, default: f64, min: Option<f64>, max: Option<f64> },
    TextInput { id: String, label: String, default: String },
    Button { id: String, label: String },
    Slider { id: String, label: String, min: f64, max: f64, default: f64 },
}

impl StreamlitApp {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            elements: Vec::new(),
            compute_fn: None,
        }
    }

    pub fn title(&mut self, text: &str) -> &mut Self {
        self.elements.push(Element::Title(text.to_string()));
        self
    }

    pub fn header(&mut self, text: &str) -> &mut Self {
        self.elements.push(Element::Header(text.to_string()));
        self
    }

    pub fn subheader(&mut self, text: &str) -> &mut Self {
        self.elements.push(Element::Subheader(text.to_string()));
        self
    }

    pub fn write(&mut self, text: &str) -> &mut Self {
        self.elements.push(Element::Markdown(text.to_string()));
        self
    }

    pub fn markdown(&mut self, text: &str) -> &mut Self {
        self.elements.push(Element::Markdown(text.to_string()));
        self
    }

    pub fn text(&mut self, text: &str) -> &mut Self {
        self.elements.push(Element::Text(text.to_string()));
        self
    }

    pub fn caption(&mut self, text: &str) -> &mut Self {
        self.elements.push(Element::Caption(text.to_string()));
        self
    }

    pub fn code(&mut self, code: &str, language: Option<&str>) -> &mut Self {
        self.elements.push(Element::Code {
            code: code.trim().to_string(),
            language: language.map(|s| s.to_string()),
        });
        self
    }

    pub fn latex(&mut self, expr: &str) -> &mut Self {
        self.elements.push(Element::Latex(expr.to_string()));
        self
    }

    pub fn divider(&mut self) -> &mut Self {
        self.elements.push(Element::Divider);
        self
    }

    pub fn badge(&mut self, text: &str, color: Option<&str>) -> &mut Self {
        self.elements.push(Element::Badge {
            text: text.to_string(),
            color: color.map(|s| s.to_string()),
        });
        self
    }

    pub fn html(&mut self, html: &str) -> &mut Self {
        self.elements.push(Element::Html(html.to_string()));
        self
    }

    pub fn number_input(&mut self, label: &str, default: f64) -> &mut Self {
        let id = format!("input_{}", self.elements.len());
        self.elements.push(Element::NumberInput {
            id,
            label: label.to_string(),
            default,
            min: None,
            max: None,
        });
        self
    }

    pub fn text_input(&mut self, label: &str, default: &str) -> &mut Self {
        let id = format!("input_{}", self.elements.len());
        self.elements.push(Element::TextInput {
            id,
            label: label.to_string(),
            default: default.to_string(),
        });
        self
    }

    pub fn slider(&mut self, label: &str, min: f64, max: f64, default: f64) -> &mut Self {
        let id = format!("input_{}", self.elements.len());
        self.elements.push(Element::Slider {
            id,
            label: label.to_string(),
            min,
            max,
            default,
        });
        self
    }

    pub fn button(&mut self, label: &str) -> &mut Self {
        let id = format!("btn_{}", self.elements.len());
        self.elements.push(Element::Button {
            id,
            label: label.to_string(),
        });
        self
    }

    pub fn on_calculate<F>(&mut self, f: F) -> &mut Self
    where
        F: Fn(HashMap<String, String>) -> Vec<(String, String)> + Send + Sync + 'static,
    {
        self.compute_fn = Some(Arc::new(f));
        self
    }

    pub async fn run(self, port: u16) {
        let content_html = Self::generate_content_html(&self.elements);
        let title = self.title.clone();
        let compute_fn = self.compute_fn.clone();

        let app = Router::new()
            .route("/", get(move || home_handler(title.clone(), content_html.clone())))
            .route("/api/calculate", get({
                move |params| calculate_handler(params, compute_fn.clone())
            }))
            .nest_service("/static", get_service(ServeDir::new("src/templates")));

        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        println!("🚀 App running on http://{}", addr);
        
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    }

    fn generate_content_html(elements: &[Element]) -> String {
        elements
            .iter()
            .map(|element| match element {
                Element::Title(text) => format!(r#"<h1 class="st-title">{}</h1>"#, Self::escape_html(text)),
                Element::Header(text) => format!(r#"<h2 class="st-header">{}</h2>"#, Self::escape_html(text)),
                Element::Subheader(text) => format!(r#"<h3 class="st-subheader">{}</h3>"#, Self::escape_html(text)),
                Element::Markdown(text) => format!(r#"<div class="st-markdown">{}</div>"#, Self::simple_markdown(text)),
                Element::Text(text) => format!(r#"<pre class="st-text">{}</pre>"#, Self::escape_html(text)),
                Element::Caption(text) => format!(r#"<p class="st-caption">{}</p>"#, Self::escape_html(text)),
                Element::Code { code, language } => format!(
                    r#"<pre class="st-code"><code class="language-{}">{}</code></pre>"#,
                    language.as_deref().unwrap_or("plaintext"),
                    Self::escape_html(code)
                ),
                Element::Latex(expr) => format!(
                    r#"<div class="st-latex">$${}$$</div>"#, 
                    expr
                ),
                Element::Divider => r#"<hr class="st-divider">"#.to_string(),
                Element::Badge { text, color } => {
                    let color_class = color.as_deref().unwrap_or("blue");
                    format!(r#"<span class="st-badge st-badge-{}">{}</span>"#, color_class, Self::escape_html(text))
                },
                Element::Html(html) => format!(r#"<div class="st-html">{}</div>"#, html),
                Element::NumberInput { id, label, default, .. } => format!(
                    r#"<div class="st-widget">
                        <label class="st-label">{}</label>
                        <input type="number" class="st-input" id="{}" value="{}" onchange="updateValues()">
                    </div>"#,
                    Self::escape_html(label), id, default
                ),
                Element::TextInput { id, label, default } => format!(
                    r#"<div class="st-widget">
                        <label class="st-label">{}</label>
                        <input type="text" class="st-input" id="{}" value="{}" onchange="updateValues()">
                    </div>"#,
                    Self::escape_html(label), id, Self::escape_html(default)
                ),
                Element::Slider { id, label, min, max, default } => format!(
                    r#"<div class="st-widget">
                        <label class="st-label">{}: <span class="st-slider-value" id="{}_value">{}</span></label>
                        <input type="range" class="st-slider" id="{}" min="{}" max="{}" value="{}" step="0.1" 
                               oninput="document.getElementById('{}_value').textContent = this.value; updateValues();">
                    </div>"#,
                    Self::escape_html(label), id, default, id, min, max, default, id
                ),
                Element::Button { id, label } => format!(
                    r#"<div class="st-widget">
                        <button class="st-button" id="{}" onclick="calculate()">{}</button>
                    </div>"#,
                    id, Self::escape_html(label)
                ),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn escape_html(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#39;")
    }

    fn simple_markdown(text: &str) -> String {
        let mut result = Self::escape_html(text);
        
        // Bold **text**
        while let Some(start) = result.find("**") {
            if let Some(end) = result[start + 2..].find("**") {
                let end = start + 2 + end;
                let content = &result[start + 2..end];
                let replacement = format!("<strong>{}</strong>", content);
                result = format!("{}{}{}", &result[..start], replacement, &result[end + 2..]);
            } else {
                break;
            }
        }
        
        // Italic *text*
        while let Some(start) = result.find('*') {
            if let Some(end) = result[start + 1..].find('*') {
                let end = start + 1 + end;
                let content = &result[start + 1..end];
                let replacement = format!("<em>{}</em>", content);
                result = format!("{}{}{}", &result[..start], replacement, &result[end + 1..]);
            } else {
                break;
            }
        }
        
        // Inline code `text`
        while let Some(start) = result.find('`') {
            if let Some(end) = result[start + 1..].find('`') {
                let end = start + 1 + end;
                let content = &result[start + 1..end];
                let replacement = format!("<code>{}</code>", content);
                result = format!("{}{}{}", &result[..start], replacement, &result[end + 1..]);
            } else {
                break;
            }
        }
        
        result
    }
}

async fn home_handler(title: String, content: String) -> Html<String> {
    let html = include_str!("templates/index.html")
        .replace("{{title}}", &title)
        .replace("{{content}}", &content);
    Html(html)
}

async fn calculate_handler(
    Query(params): Query<Params>,
    compute_fn: Option<ComputeFn>,
) -> Json<Vec<(String, String)>> {
    if let Some(func) = compute_fn {
        let values: HashMap<String, String> = serde_json::from_str(&params.values).unwrap_or_default();
        let result = func(values);
        Json(result)
    } else {
        Json(Vec::new())
    }
}
