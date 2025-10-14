use stripe::{Client, CreatePaymentIntent, Currency, PaymentIntent};
use std::env;
use std::str::FromStr;

pub struct StripeClient {
    client: Client,
}

impl StripeClient {
    pub fn new() -> Self {
        let secret_key = env::var("STRIPE_SECRET_KEY")
            .expect("STRIPE_SECRET_KEY must be set");
        let client = Client::new(secret_key);
        Self { client }
    }

    pub async fn create_payment_intent(
        &self,
        amount: f64,
        currency: &str,
        description: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let currency_parsed = Currency::from_str(currency)
            .unwrap_or(Currency::USD);
        
        let mut params = CreatePaymentIntent::new(
            (amount * 100.0) as i64, // Stripe usa centavos
            currency_parsed,
        );
        
        if let Some(desc) = description {
            params.description = Some(desc);
        }

        let intent = PaymentIntent::create(&self.client, params).await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        
        Ok(intent.client_secret.unwrap_or_default())
    }
}
