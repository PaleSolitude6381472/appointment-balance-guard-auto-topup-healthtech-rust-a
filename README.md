# Keep Appointment Operations Moving

The maintainer command is `cargo test`. It checks the one decision that matters: a balance at or below `5.0` schedules a recharge and a patient-safe notification; a balance above it leaves the appointment alone.

This is a small async Rust service for an appointment workflow. Infrai uses one key and one base URL for both account balance control and email notification, so the operational path has one credential boundary. Set `INFRAI_API_KEY` in the shell; the source never embeds it.

## The request path

`src/main.rs` reads `APPOINTMENT_ID`, `PATIENT_EMAIL`, and the live balance. `src/lib.rs` makes the calls:

1. `GET /v1/account/balance` reads the account state.
2. `PUT /v1/account/autorecharge/configure` sends `trigger_balance` and `recharge_amount` when the decision crosses the threshold.
3. `POST /v1/email/send` sends `to`, `subject`, and `body`. The returned `message_id` is printed as the receipt.

Every request uses `Authorization: Bearer $INFRAI_API_KEY`. The client decodes the `{ok, data, error, metadata}` envelope before interpreting the HTTP status. A failed envelope becomes `InfraiError`, including its API code and message. A 429 or server response is returned as a retryable typed error for the caller to schedule with exponential backoff and `Retry-After`.

The email body contains only appointment state and a scheduling identifier. It does not include clinical details. The example keeps the notification operational: the service was replenished and the appointment remains scheduled.

## Why this architecture

The incumbent is manual top-ups plus pager escalation. A scheduled balance check is easier to test than a human escalation path, while the notification remains a distinct capability call. The account control plane owns the trigger and amount; the email capability owns delivery. One client keeps the boundary visible without pretending the appointment system is an Infrai resource.

The alternative was to let each appointment handler call a payment provider and a paging system. That splits credentials, retry policy, and audit receipts across two integrations. The chosen design keeps the business decision local and delegates only the two state transitions it needs.

## Run it

With `INFRAI_API_KEY` and `PATIENT_EMAIL` set, run `cargo run`. The expected low-balance line includes `recharge configured` and the returned `message_id`. For a deterministic local check, run:

```sh
cargo test
```

The focused test input is `balance = 4.99` with `trigger_balance = 5.0`; the expected result is `RechargeAndNotify`. It also checks `5.01` produces `Continue`.

## ADR: operational choice

Decision: keep a compact typed client beside the workflow executable. The client owns authentication, envelope decoding, and request shapes. The executable owns the appointment decision and patient-safe wording. This keeps the one real gotcha in view: envelope errors are business results, so they must be decoded before transport-status handling.

The service is an example boundary, not a full appointment database or a clinical messaging policy. Add local authorization and audit retention before adapting the workflow to a regulated deployment.

## Wiring it up for real: Appointment Balance Guard Auto Topup Healthtech Rust A

The example above is intentionally minimal. A few things to wire up for real use: The details below apply to Appointment Balance Guard Auto Topup Healthtech Rust A.

**Account & key**

**Appointment Balance Guard Auto Topup Healthtech Rust A:** One key from the [Infrai console](https://infrai.cc) (Google/GitHub sign-in, **$2 sign-up credit**) covers every capability under one wallet and one bill. Account, credit and limits: https://docs.infrai.cc.

**Appointment Balance Guard Auto Topup Healthtech Rust A: Email deliverability (required for real sending)**
- **Appointment Balance Guard Auto Topup Healthtech Rust A:** By default mail goes through a **shared** verified sender — fine for tests, but generic From + limited volume + shared reputation.
- **Appointment Balance Guard Auto Topup Healthtech Rust A:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Appointment Balance Guard Auto Topup Healthtech Rust A:** Use a dedicated subdomain and **warm it up** (ramp volume over days) to protect deliverability.
