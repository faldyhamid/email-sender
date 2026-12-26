use axum::{Json, Router, 
    http::{StatusCode, HeaderMap}, 
    routing::{get, post},
    middleware::{from_fn, Next}, 
    extract::Request,
    response::Response
};
use bcrypt;
use dotenvy::dotenv;
use lettre::message::{Mailbox, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use serde::{Deserialize, Serialize};
use tracing::{Level, info};
use tracing_subscriber;
use tower_http::{trace::TraceLayer};
use tower::ServiceBuilder;

#[derive(Serialize, Deserialize)]
struct NewEmail {
    email: String,
    body: String,
    hash: String,
}

#[tokio::main]
async fn main() -> Result<(), StatusCode> {
    // initialize tracing for logging
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    // build our application with a route
    let app = Router::new()
        // `GET /` goes to `base`
        .route("/", get(base))
        .route("/sendEmail", post(email_sending))
        .layer(from_fn(authenticate_hash));

    // run our app with hyper, listening globally on port 5000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();
    info!("Server is running on http://0.0.0.0:5000");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}

// handler for GET /
async fn base() -> &'static str {
    "Hello, world!"
}

async fn email_sending(Json(new_email): Json<NewEmail>) {
    // -> Result<String, StatusCode> {
    dotenv().ok();
    let smtp_username = std::env::var("SMTP_USERNAME").expect("SMTP_USERNAME must be set!");
    let smtp_password = std::env::var("SMTP_PASSWORD").expect("SMTP_PASSWORD must be set!");
    let smtp_server = std::env::var("SMTP_SERVER").expect("SMTP_SERVER must be set!");
    let email_destination_name =
        std::env::var("EMAIL_DESTINATION_NAME").expect("EMAIL_DESTINATION_NAME must be set!");
    let email_destination_address =
        std::env::var("EMAIL_DESTINATION_ADDRESS").expect("EMAIL_DESTINATION_ADDRESS must be set!");
    let secret: String = std::env::var("SECRET").expect("SECRET must be set!");

    

    let email = Message::builder()
        .from(Mailbox::new(
            Some(new_email.email.to_owned()),
            new_email.email.to_owned().parse().unwrap(),
        ))
        .reply_to(Mailbox::new(
            Some(new_email.email.to_owned()),
            new_email.email.parse().unwrap(),
        ))
        .to(Mailbox::new(
            Some(email_destination_name.to_owned()),
            email_destination_address.parse().unwrap(),
        ))
        .subject("It works but...")
        .header(ContentType::TEXT_PLAIN)
        .body(String::from(new_email.body))
        .unwrap();

    let creds = Credentials::new(smtp_username.to_owned(), smtp_password.to_owned());

    // Open a remote connection to gmail
    let mailer = SmtpTransport::relay(&smtp_server)
        .unwrap()
        .credentials(creds)
        .build();

    // Send the email
    match mailer.send(&email) {
        Ok(_) => println!("Email sent successfully!"),
        Err(e) => panic!("Could not send email: {e:?}"),
    }
}

async fn authenticate_hash(
    header: HeaderMap, 
    request: Request, 
    next: Next
) -> Result<Response, StatusCode> {
    match get_token(&header){
        Some (token) if token_is_valid(token) => {
            let response = next.run(request).await;
            Ok(response)
        }
        _ => {
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

fn get_token(headers: &HeaderMap) -> Option<&str> {
    if headers.contains_key("hash") {
        let token = headers.get("hash");
        Some(token.as_ref());
    } else {
        None
    }
}

fn token_is_valid(token: &str) -> bool {
    // ...
}