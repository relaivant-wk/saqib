// ai.rs - AI integration for Gemini API and persona analysis

use crate::states::DemoConfiguration;
use once_cell::sync::Lazy;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

// Helper function to extract JSON from markdown code blocks
fn extract_json_from_response(text: &str) -> String {
    let trimmed = text.trim();

    // Check if the text starts with ```json and ends with ```
    if trimmed.starts_with("```json") && trimmed.ends_with("```") {
        // Extract the content between the code block markers
        let content = trimmed.strip_prefix("```json").unwrap();
        let content = content.strip_suffix("```").unwrap();
        return content.trim().to_string();
    }

    // Check if the text starts with ``` and ends with ``` (generic code block)
    if trimmed.starts_with("```") && trimmed.ends_with("```") {
        // Find the first newline after the opening ```
        if let Some(first_newline) = trimmed.find('\n') {
            let content = &trimmed[first_newline + 1..];
            let content = content.strip_suffix("```").unwrap_or(content);
            return content.trim().to_string();
        }
    }

    // If no markdown wrapper found, return the original text
    trimmed.to_string()
}

pub static CHAT_MODELS: Lazy<Mutex<Option<Vec<serde_json::Value>>>> =
    Lazy::new(|| Mutex::new(None));

// Public accessor for CHAT_MODELS status
pub fn get_models_status() -> Result<String, String> {
    let models = CHAT_MODELS.lock().unwrap();
    match &*models {
        Some(v) if !v.is_empty() => Ok(format!("Models loaded: {} available", v.len())),
        Some(_) => Err("No models found in cache".to_string()),
        None => Err("Models not initialized".to_string()),
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeminiTextPart {
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeminiContent {
    pub role: String,
    pub parts: Vec<GeminiTextPart>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeminiRequest {
    pub contents: Vec<GeminiContent>,
}

// Prospect persona structure matching salesforce.json format
#[derive(Debug, Serialize, Deserialize)]
pub struct ProspectPersona {
    pub contact_info: ContactInfo,
    pub company_info: CompanyInfo,
    pub deal_info: DealInfo,
    pub interaction_history: Vec<InteractionHistory>,
    pub pain_points: Vec<String>,
    pub decision_criteria: Vec<String>,
    pub competitors: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContactInfo {
    pub name: String,
    pub title: String,
    pub company: String,
    pub email: String,
    pub phone: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompanyInfo {
    pub name: String,
    pub industry: String,
    pub size: String,
    pub revenue: String,
    pub headquarters: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DealInfo {
    pub opportunity_id: String,
    pub stage: String,
    pub amount: String,
    pub probability: String,
    pub close_date: String,
    pub next_steps: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InteractionHistory {
    pub date: String,
    #[serde(rename = "type")]
    pub interaction_type: String,
    pub summary: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompanyAnalysis {
    pub name: String,
    pub products: Vec<String>,
    pub services: Vec<String>,
    pub recent_news: Vec<String>,
    pub company_updates: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SuccessStory {
    pub title: String,
    pub company: String,
    pub industry: String,
    pub challenge: String,
    pub solution: String,
    pub results: String,
    pub relevance_to_prospect: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SuccessStories {
    pub success_stories: Vec<SuccessStory>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PricingInfo {
    pub pricing_tiers: Vec<PricingTier>,
    pub infographic_data: InfographicData,
    pub relevant_links: Vec<RelevantLink>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PricingTier {
    pub name: String,
    pub price: String,
    pub features: Vec<String>,
    pub best_for: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InfographicData {
    pub roi_metrics: Vec<String>,
    pub cost_savings: Vec<String>,
    pub performance_improvements: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RelevantLink {
    pub title: String,
    pub url: String,
    pub description: String,
}

pub async fn load_models() -> Result<(), String> {
    let anon_api_key = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZSIsInJlZiI6Im1mb3RnbHl0bnhjaWd0emFtcWJ1Iiwicm9sZSI6ImFub24iLCJpYXQiOjE3NTY4MzIwOTgsImV4cCI6MjA3MjQwODA5OH0.FBoegWws7aQV85SdiqvFM56f___HeZGoteZDVN2tEmY";
    let url = "https://mfotglytnxcigtzamqbu.supabase.co/rest/v1/Models?select=*";
    let client = Client::new();
    let res = client
        .get(url)
        .header("Authorization", format!("Bearer {}", anon_api_key))
        .header("apikey", anon_api_key)
        .send()
        .await
        .map_err(|e| format!("Request error: {}", e))?;

    let status = res.status();
    let text = res.text().await.map_err(|e| format!("Read error: {}", e))?;
    if !status.is_success() {
        return Err(format!("API error ({}): {}", status, text));
    }

    let v: Vec<serde_json::Value> =
        serde_json::from_str(&text).map_err(|e| format!("Parse error: {}", e))?;
    let mut models = CHAT_MODELS.lock().unwrap();
    *models = Some(v);
    Ok(())
}

async fn call_gemini_api_structured<T>(
    prompt: String,
    schema: serde_json::Value,
) -> Result<T, String>
where
    T: serde::de::DeserializeOwned,
{
    // Ensure models are loaded first
    if let Err(e) = load_models().await {
        println!("Warning: Failed to load models: {}", e);
    }

    // Try to find the model in CHAT_MODELS
    let model_obj = {
        let models = CHAT_MODELS.lock().unwrap();
        models.as_ref().and_then(|models| {
            models
                .iter()
                .find(|m| m["model"].as_str() == Some("gemini-2.5-flash-lite"))
                .cloned()
        })
    };

    // Use fallback configuration if model not found in cache
    let (endpoint, api_key) = if let Some(model_obj) = model_obj {
        (
            model_obj["endpoint"].as_str().unwrap_or("https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash-lite:generateContent").to_string(),
            model_obj.get("api_key").and_then(|v| v.as_str()).unwrap_or("AIzaSyCeNbjHri_G1H_Ra_YdDbg6WaN6BfAT8os").to_string()
        )
    } else {
        println!("Warning: Using fallback Gemini configuration");
        (
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash-lite:generateContent".to_string(),
            "AIzaSyCeNbjHri_G1H_Ra_YdDbg6WaN6BfAT8os".to_string()
        )
    };

    let client = Client::new();
    let body = serde_json::json!({
        "contents": [{
            "role": "user",
            "parts": [{
                "text": prompt
            }]
        }],
        "generationConfig": {
            "response_mime_type": "application/json",
            "response_schema": schema
        }
    });

    let res = client
        .post(&endpoint)
        .json(&body)
        .header("x-goog-api-key", &api_key)
        .send()
        .await
        .map_err(|e| format!("Request error: {}", e))?;

    let status = res.status();
    let text = res.text().await.map_err(|e| format!("Read error: {}", e))?;
    if !status.is_success() {
        return Err(format!("API error ({}): {}", status, text));
    }

    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("Parse error: {}", e))?;
    let json_response = v["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("");

    println!("Structured JSON response: {}", json_response);

    // Extract JSON from potential markdown wrapper
    let clean_json = extract_json_from_response(json_response);

    // Parse the JSON response directly
    let result: T = serde_json::from_str(&clean_json).map_err(|e| {
        format!(
            "Failed to parse structured JSON: {} | Raw response: {} | Cleaned: {}",
            e, json_response, clean_json
        )
    })?;

    Ok(result)
}

// JSON Schema generation functions
fn get_prospect_persona_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "contact_info": {
                "type": "object",
                "properties": {
                    "name": {"type": "string"},
                    "title": {"type": "string"},
                    "company": {"type": "string"},
                    "email": {"type": "string"},
                    "phone": {"type": "string"}
                },
                "required": ["name", "title", "company", "email", "phone"]
            },
            "company_info": {
                "type": "object",
                "properties": {
                    "name": {"type": "string"},
                    "industry": {"type": "string"},
                    "size": {"type": "string"},
                    "revenue": {"type": "string"},
                    "headquarters": {"type": "string"}
                },
                "required": ["name", "industry", "size", "revenue", "headquarters"]
            },
            "deal_info": {
                "type": "object",
                "properties": {
                    "opportunity_id": {"type": "string"},
                    "stage": {"type": "string"},
                    "amount": {"type": "string"},
                    "probability": {"type": "string"},
                    "close_date": {"type": "string"},
                    "next_steps": {"type": "string"}
                },
                "required": ["opportunity_id", "stage", "amount", "probability", "close_date", "next_steps"]
            },
            "interaction_history": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "date": {"type": "string"},
                        "type": {"type": "string"},
                        "summary": {"type": "string"}
                    },
                    "required": ["date", "type", "summary"]
                }
            },
            "pain_points": {
                "type": "array",
                "items": {"type": "string"}
            },
            "decision_criteria": {
                "type": "array",
                "items": {"type": "string"}
            },
            "competitors": {
                "type": "array",
                "items": {"type": "string"}
            }
        },
        "required": ["contact_info", "company_info", "deal_info", "interaction_history", "pain_points", "decision_criteria", "competitors"]
    })
}

fn get_company_analysis_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "name": {"type": "string"},
            "products": {
                "type": "array",
                "items": {"type": "string"}
            },
            "services": {
                "type": "array",
                "items": {"type": "string"}
            },
            "recent_news": {
                "type": "array",
                "items": {"type": "string"}
            },
            "company_updates": {
                "type": "array",
                "items": {"type": "string"}
            }
        },
        "required": ["name", "products", "services", "recent_news", "company_updates"]
    })
}

fn get_success_stories_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "success_stories": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "title": {"type": "string"},
                        "company": {"type": "string"},
                        "industry": {"type": "string"},
                        "challenge": {"type": "string"},
                        "solution": {"type": "string"},
                        "results": {"type": "string"},
                        "relevance_to_prospect": {"type": "string"}
                    },
                    "required": ["title", "company", "industry", "challenge", "solution", "results", "relevance_to_prospect"]
                }
            }
        },
        "required": ["success_stories"]
    })
}

fn get_pricing_info_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "pricing_tiers": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "price": {"type": "string"},
                        "features": {
                            "type": "array",
                            "items": {"type": "string"}
                        },
                        "best_for": {"type": "string"}
                    },
                    "required": ["name", "price", "features", "best_for"]
                }
            },
            "infographic_data": {
                "type": "object",
                "properties": {
                    "roi_metrics": {
                        "type": "array",
                        "items": {"type": "string"}
                    },
                    "cost_savings": {
                        "type": "array",
                        "items": {"type": "string"}
                    },
                    "performance_improvements": {
                        "type": "array",
                        "items": {"type": "string"}
                    }
                },
                "required": ["roi_metrics", "cost_savings", "performance_improvements"]
            },
            "relevant_links": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "title": {"type": "string"},
                        "url": {"type": "string"},
                        "description": {"type": "string"}
                    },
                    "required": ["title", "url", "description"]
                }
            }
        },
        "required": ["pricing_tiers", "infographic_data", "relevant_links"]
    })
}

pub async fn analyze_prospect_website(
    config: &DemoConfiguration,
) -> Result<ProspectPersona, String> {
    // Ensure models are loaded
    if let Err(e) = load_models().await {
        eprintln!("load_models error: {}", e);
    }

    let known_info_context = if config.known_information.is_empty() {
        "No specific information is known about this contact. Use 'Unknown' or 'Not Available' for any information that cannot be determined from the website.".to_string()
    } else {
        format!("Known information about this contact: {}. For any missing information not provided here or determinable from the website, use 'Unknown' or 'Not Available'.", config.known_information.join(", "))
    };

    let discovery_context = if config.call_scenario.to_lowercase().contains("discovery")
        || config.call_scenario.to_lowercase().contains("cold")
    {
        "\n\nSince this is a Discovery/Cold call scenario:
- Focus on general industry pain points and challenges that would be publicly known
- Use information from 10-K/10-Q filings, recent news articles, and industry reports where relevant
- For pain points and decision criteria, base them on general industry knowledge and public company information
- If specific contact information is not available, use realistic but clearly generated examples
- Include sources for any specific claims about pain points or challenges (e.g., 'Based on recent earnings call', 'Industry trend from [source]')"
    } else {
        ""
    };

    let prompt = format!(
        r#"Please analyze the website {} and create a detailed prospect persona for a {} call scenario.

Contact Name: {}
Call Scenario: {}
{}{}

IMPORTANT INSTRUCTIONS:
- If information is not available from the website, use "Unknown" or "Not Available" 
- For discovery/cold calls, focus on publicly available information and general industry challenges
- Generate realistic but clearly synthetic contact details when specific information isn't available
- For pain points in discovery calls, base them on industry trends and public company information
- Always provide sources when referencing specific company challenges or news

Please create a comprehensive persona following the exact JSON schema structure."#,
        config.website_url,
        config.call_scenario,
        config.speaker_b_name,
        config.call_scenario,
        known_info_context,
        discovery_context
    );

    let schema = get_prospect_persona_schema();
    let persona: ProspectPersona = call_gemini_api_structured(prompt, schema).await?;

    Ok(persona)
}

pub async fn analyze_company_website(company_domain: &str) -> Result<CompanyAnalysis, String> {
    // Ensure models are loaded
    if let Err(e) = load_models().await {
        eprintln!("load_models error: {}", e);
    }

    let prompt = format!(
        r#"Please analyze the website {} and extract information about our company's products and solutions.

IMPORTANT INSTRUCTIONS:
- If specific information is not available from the website, use "Not Available" or "Unknown"
- Focus on publicly available information from the website
- For recent news, check for press releases, blog posts, or news sections on the website
- Include specific product names and service offerings where available

Please provide a detailed analysis following the exact JSON schema structure."#,
        company_domain
    );

    let schema = get_company_analysis_schema();
    let analysis: CompanyAnalysis = call_gemini_api_structured(prompt, schema).await?;

    Ok(analysis)
}

pub async fn find_relevant_success_stories(
    company_domain: &str,
    prospect_persona: &ProspectPersona,
) -> Result<SuccessStories, String> {
    // Ensure models are loaded
    if let Err(e) = load_models().await {
        eprintln!("load_models error: {}", e);
    }

    let prompt = format!(
        r#"Based on the website {} and the following prospect information, find or create relevant success stories and case studies.

Prospect Industry: {}
Company Size: {}
Pain Points: {}

IMPORTANT INSTRUCTIONS:
- Search for case studies, success stories, or customer testimonials on the website
- If specific stories aren't available, create realistic examples based on the prospect's industry and pain points
- Focus on quantifiable results and outcomes
- Ensure relevance to the prospect's specific challenges
- Include specific details that would resonate with this prospect's situation

Please provide 2-3 success stories following the exact JSON schema structure."#,
        company_domain,
        prospect_persona.company_info.industry,
        prospect_persona.company_info.size,
        prospect_persona.pain_points.join(", ")
    );

    let schema = get_success_stories_schema();
    let stories: SuccessStories = call_gemini_api_structured(prompt, schema).await?;

    Ok(stories)
}

pub async fn generate_pricing_infographic(company_domain: &str) -> Result<PricingInfo, String> {
    // Ensure models are loaded
    if let Err(e) = load_models().await {
        eprintln!("load_models error: {}", e);
    }

    let prompt = format!(
        r#"Please analyze the website {} and extract comprehensive pricing information. If specific pricing isn't available, create a realistic pricing structure based on the company type and solutions offered.

IMPORTANT INSTRUCTIONS:
- Extract actual pricing from the website if available, otherwise create realistic estimates
- Generate comprehensive infographic data including ROI metrics, cost savings, and performance improvements
- Include relevant links to pricing pages, documentation, case studies, or resources
- Focus on value propositions and business benefits
- Provide quantifiable metrics where possible

Please provide comprehensive pricing information following the exact JSON schema structure."#,
        company_domain
    );

    let schema = get_pricing_info_schema();
    let pricing: PricingInfo = call_gemini_api_structured(prompt, schema).await?;

    Ok(pricing)
}
