use appointment_balance_guard::{decide, AppointmentAction, AutoRecharge, EmailRequest, InfraiClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = InfraiClient::from_env()?;
    let appointment_id = std::env::var("APPOINTMENT_ID").unwrap_or_else(|_| "demo-appointment".into());
    let patient_email = std::env::var("PATIENT_EMAIL").unwrap_or_else(|_| "care-team@example.org".into());
    let trigger_balance = 5.0;
    let balance = client.account_balance().await?.balance.unwrap_or(0.0);

    match decide(balance, trigger_balance) {
        AppointmentAction::Continue => println!("appointment {appointment_id}: balance {balance:.2}, continue"),
        AppointmentAction::RechargeAndNotify => {
            client.configure_autorecharge(&AutoRecharge { trigger_balance, recharge_amount: 25.0 }).await?;
            let email = EmailRequest { to: &patient_email, subject: "Appointment service replenished", body: &format!("Appointment {appointment_id} remains scheduled. The service balance was replenished.") };
            let receipt = client.send_email(&email).await?;
            println!("appointment {appointment_id}: recharge configured; notification {} queued", receipt.message_id);
        }
    }
    Ok(())
}

