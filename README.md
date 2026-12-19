# kenari-pay-sdk

The merchant SDK for kenari-pay, the watch-only deposit gateway kenari.id runs for its own
payments. kenari asks for a customer's permanent deposit address, the customer sends a stablecoin to
it, and the gateway reports the deposit through a signed webhook and a pull feed. The same gateway
serves outside merchants as Kenari Pay for GoPay: QRIS payments on the merchant's own GoPay merchant
account, reported the same way. The SDK is public so the checks below can be read and reviewed.

What a merchant has to get right is small and easy to get wrong, and this crate does exactly that
part:

- refuse an address that does not pay the merchant's own wallet,
- refuse a webhook that is not signed,
- credit only a confirmed deposit,
- advance the feed cursor only after a deposit has been processed.

It holds no secret and opens no connection. It is the wire types, the address check, the webhook
check and the building of requests, tested against the gateway's own examples. The merchant
reference (`https://pay.kenari.id/llms-full.txt`), its OpenAPI (`/openapi.json`) and the public
contract files (`/contract/{name}.json`) need no key. The operator sections of the gateway's
`docs/api.md` answer only to the operator's credentials (the sandbox's on
`https://pay-sandbox.kenari.id`).

## Install

The crate is not on crates.io yet. Depend on it by git and pin a revision:

```toml
[dependencies]
kenari-pay-sdk = { git = "https://github.com/kenarihq/kenari-pay-sdk", rev = "<commit>" }
```

The crate never opens a connection by itself, so it works with whatever HTTP client you already
run. The off by default feature `reqwest` adds `client::Client`, the calls ready made over
`reqwest` with a 5 s connect and a 20 s total timeout and no redirects.

## Quickstart

### 1. Keys

A merchant holds an API key (`kp_test_...` on the sandbox, `kp_live_...` on live) and a webhook
secret (`whsec_...`). On live the merchant calls go to `https://pay-api.kenari.id`, and
`https://pay.kenari.id` serves the portal and the docs. The sandbox answers both on
`https://pay-sandbox.kenari.id`. Every object carries `livemode`, and the check below refuses any
whose `livemode` is not the mode you run in.

A Kenari Pay for GoPay merchant also has QRIS test mode on the live gateway: a test key
(`kp_test_...`, made in the portal and sent to `https://pay-api.kenari.id` like the live key) and a
test webhook secret. The webhook URL is optional: a server or a bot with no public URL reads the
pull feed instead. With the test key every QRIS call makes and reads test invoices only, which
answer `livemode: false`, and their webhooks go to the test webhook URL signed with the test secret.
Run your QRIS code with the test key and `live = false`, then switch to the live key and
`live = true`. Every call other than the QRIS ones refuses the test key with `403`.

### 2. Say what you trust

Everything in `Trust` is yours. None of it comes from the gateway, which is the point: an address
the gateway made up cannot pass by agreeing with itself.

```rust
use kenari_pay_sdk::address::{pins, Trust};
use kenari_pay_sdk::wire::Family;

fn trust() -> Result<Trust, kenari_pay_sdk::address::TrustError> {
    Ok(Trust::new()
        // The EVM chains you accept deposits on, and the factory you trust on each.
        .chains(Family::Evm, ["base-sepolia"])
        .pin("base-sepolia", pins::BASE_SEPOLIA)
        // Your own payout wallets. The first is the one new addresses must be sealed to.
        .payouts(Family::Evm, ["0xeb1aaeefe4370f06e25bc4bf41e6dc3807fa6dc1"])?
        // The most you agreed to pay, in basis points. 50 is 0.5 percent.
        .max_fee_bps(50))
}
```

Build it once at start up and do not start when it returns an error. A chain with no pin refuses
every forwarder address.

On live, `Trust::new().live_forwarders()` accepts Base and Polygon with the factories this release
pins (`pins::LIVE`), so the payout wallet is all you add. `api::origin_of_key` answers the origin
and the mode of a `kp_live_` or `kp_test_` key. It reads every `kp_test_` key as the sandbox's: a
QRIS test mode key from the live portal calls `https://pay-api.kenari.id`, so pass that origin
yourself for it.

```rust
use kenari_pay_sdk::address::Trust;
use kenari_pay_sdk::api::{origin_of_key, Api};
use kenari_pay_sdk::wire::Family;

/// None for any key but a `kp_live_` one, so a process meant for live never runs on the sandbox.
fn live(api_key: &str, payout: &str) -> Option<(Api, Trust)> {
    let (origin, livemode) = origin_of_key(api_key)?;
    if !livemode {
        return None;
    }
    let api = Api::new(origin, api_key).ok()?;
    let trust = Trust::new().live_forwarders().payouts(Family::Evm, [payout]).ok()?;
    Some((api, trust))
}
```

### 3. Allocate an address, verify it, then show it

`Api` renders each call to plain data and decodes the answer. You send the request with your own
client.

```rust
use kenari_pay_sdk::address::{self, Expect, Trust};
use kenari_pay_sdk::api::{Api, HttpRequest};
use kenari_pay_sdk::wire::{Address, Family};

/// The request that asks for a customer's address. Send it with your HTTP client.
fn ask(api: &Api, customer_ref: &str) -> HttpRequest {
    api.create_address(customer_ref, Family::Evm)
}

/// What to do with the answer. Returns the address to show, or an error to alert on.
fn check(
    trust: &Trust,
    customer_ref: &str,
    status: u16,
    body: &[u8],
) -> Result<String, Box<dyn std::error::Error>> {
    let answer: Address = Api::decode(status, body)?;
    // `false` is the sandbox, `true` is live.
    let expect = Expect::new(customer_ref, Family::Evm, false);
    let verified = address::verify(&answer, &expect, trust)?;
    // Show and store this spelling, the one that was checked.
    Ok(verified.address)
}
```

`verify` passes a forwarder address only when its block is present, the factory and the
implementation equal your pin for every EVM chain you listed, the payout is one of your wallets, the
fee is at most your maximum, and the address recomputes from all of it. A pool address passes only
when its attestation verifies under the key you hold for its epoch. Anything else is a `Refusal`
with a fixed text: never show that address, alert a person.

`Verified::sealed_to_current()` says whether a forwarder is sealed to the first of your payout
wallets, which tells a current address from one made for an older wallet. An address keeps paying
the wallet it was made for, so remove a lost wallet from your list to stop accepting addresses
sealed to it.

### 4. Take deposits from the pull feed

The feed is the truth. Webhooks are a faster hint and can be late, repeated or out of order. The
rule is: **advance the cursor only after a deposit has been processed, and stop at the first one
that fails**, so it is read again next time.

```rust
use kenari_pay_sdk::api::{Api, ApiError, HttpRequest};
use kenari_pay_sdk::feed::Cursor;
use kenari_pay_sdk::wire::{Deposit, DepositStatus, DepositsPage};

/// Your idempotent work for one deposit. Return `Err` to stop and read it again next time.
fn process(deposit: &Deposit) -> Result<(), String> {
    match deposit.status {
        // Credit once per `deposit.key`, only when confirmed and not below the minimum.
        DepositStatus::Confirmed if !deposit.below_minimum => {
            let _units = deposit.amount_units().ok_or("amount is not a number")?;
            // Re-fetch it with `api.deposit(&deposit.key)` first. Check that the re-fetched
            // `livemode` is your mode and that `simulated` is false on live, then credit.
            Ok(())
        }
        // Never debit on a reverted deposit without a person. Alert instead.
        DepositStatus::Reverted => Ok(()),
        _ => Ok(()),
    }
}

/// One pass over the feed. `send` is your HTTP client: it returns the status and the body.
fn poll(
    api: &Api,
    cursor: &mut Cursor,
    mut send: impl FnMut(HttpRequest) -> (u16, Vec<u8>),
    mut store: impl FnMut(i64),
) -> Result<(), ApiError> {
    loop {
        let (status, body) = send(cursor.next(api, 100));
        let page: DepositsPage = Api::decode(status, &body)?;
        for deposit in &page.deposits {
            if process(deposit).is_err() {
                return Ok(()); // stop here, read it again next pass
            }
            cursor.advance_to(deposit.seq);
            store(cursor.after_seq()); // in the same transaction as the credit, when you can
        }
        if !page.has_more {
            return Ok(());
        }
    }
}
```

A complete loop over `reqwest` is in `examples/poll.rs`. Run it with
`KENARI_PAY_API_KEY=kp_test_... cargo run --example poll --features reqwest`.

### 5. Check webhooks, if you want them

```rust
use kenari_pay_sdk::webhook::{self, WebhookError};

/// `signature` is the `Kenari-Pay-Signature` header, `body` the raw request body before any
/// parsing, `secret` your `whsec_...` and `now` your own clock in unix seconds.
fn on_webhook(signature: &str, body: &[u8], secret: &str, now: i64) -> Result<(), WebhookError> {
    let event = webhook::verify(signature, body, secret, now)?;
    if let Some(deposit) = &event.deposit {
        // The body carries ids only. Re-fetch `deposit.key` and act on that.
        let _key = &deposit.key;
    }
    if let Some(invoice) = &event.qris_invoice {
        // The same for a QRIS invoice: re-fetch `invoice.invoice_id` and act on that.
        let _id = &invoice.invoice_id;
    }
    if let Some(invoice) = &event.alipay_invoice {
        // And for an Alipay invoice.
        let _id = &invoice.invoice_id;
    }
    if let Some(subscription) = &event.subscription {
        // The merchant's Kenari Pay subscription changed: read `GET /v1/subscription` again.
        let _id = &subscription.subscription_id;
    }
    // All are `None` for an event type this SDK does not know. Ignore it and answer 2xx.
    Ok(()) // answer 2xx fast
}
```

The check is HMAC-SHA256 over `"<t>.<raw body>"`, compared in constant time, with a 300 s
tolerance either way. An empty secret refuses every webhook. A webhook proves the request came from
the gateway and not that the body is true, so never act on the body.

### 6. Credit rules

- Credit a deposit once per `key`, only when its `status` is `confirmed` and `below_minimum` is
  false, and only after a re-fetch. Check the re-fetched deposit, not the page that listed it.
- Its `livemode` must be the mode you run in. An object from the other network is never money of
  this one.
- `simulated` is `true` only for a deposit made with `POST /v1/sandbox/deposits`. It has no
  transaction on any chain, so never credit it on live. The live gateway always says `false`, so a
  `simulated` deposit there means something is wrong: stop and alert a person. On the sandbox you
  may credit it like a real one, which is how you test your flow.
- `detected` and `orphaned` are not creditable. `orphaned` can come back to `detected`.
- `reverted` means a confirmed deposit vanished. Alert a person and never debit automatically.
- A status or event type the SDK does not know decodes to `Unknown`. Never credit it, and put it
  where a person will see it.
- Amounts are decimal strings. `Deposit::amount_units()` parses one and gives `None` for anything
  that is not plain digits.

### 7. QRIS invoices, if the operator enabled them

A merchant the operator enabled QRIS for can also take rupiah, and a Kenari Pay for GoPay merchant
takes only rupiah. The gateway turns the static QRIS of the merchant's own GoPay merchant account
into one QRIS per invoice, adds a unique code of Rp0 to Rp999 to your amount so each open invoice
of an amount is told apart, and marks the invoice paid when exactly that amount lands. With
`unique_code_mode: Some(UniqueCodeMode::Subtract)` the code is taken off your amount instead, so the
customer never pays more than you showed: take the code from your own fee, and ask a
`max_unique_code` no larger than that fee. `QrisInvoice::unique_code_mode` says which one the invoice used.
`min_unique_code` sets the smallest code taken (1 when left out): with `Some(100)` and a
`max_unique_code` of `Some(500)` the gateway takes the smallest free code from 100, past 500 only
when every one up to it is held, and never under 100. With
`unique_code_pick: Some(UniqueCodePick::Random)` it takes a free code of that range at random
instead of the smallest.
An invoice is open 15 minutes unless you ask `expires_in` (300 to 3600 seconds), and a payment up to
an hour after `expires_at` still pays it.

```rust
use kenari_pay_sdk::api::{Api, ApiError, HttpRequest};
use kenari_pay_sdk::wire::{CreateQrisInvoice, MatchedBy, QrisInvoice};

/// The request for an invoice. `reference` is your own payment id: the same one again returns the
/// same invoice, so a retry after a timeout is safe.
fn ask(api: &Api, payment_id: &str, customer_ref: &str, amount_idr: i64) -> HttpRequest {
    let invoice = CreateQrisInvoice {
        // Keep the code small, so the total stays close to your amount.
        max_unique_code: Some(99),
        ..CreateQrisInvoice::new(payment_id, customer_ref, amount_idr)
    };
    api.create_qris_invoice(&invoice)
}

/// Show `qris` as a QR code and `amount_due` as the total, with the code as its own line.
fn show(status: u16, body: &[u8]) -> Result<(String, i64), ApiError> {
    let invoice: QrisInvoice = Api::decode(status, body)?;
    Ok((invoice.qris, invoice.amount_due))
}

/// After a `qris_invoice.paid` webhook or a feed item: re-fetch with `api.qris_invoice(id)` and
/// decide on that answer.
fn creditable(invoice: &QrisInvoice, live: bool) -> bool {
    invoice.livemode == live
        && invoice.paid_exactly()
        && !(live && invoice.matched_by == Some(MatchedBy::Simulated))
}
```

- Credit an invoice once per `id`, after a re-fetch, only when `paid_exactly()` holds: `status` is
  `paid` and `paid_amount` is `amount_due`. A paid invoice with another amount was assigned by hand,
  by an operator (`matched_by` `operator`) or by you in the portal (`merchant`), so hold it for a
  person.
- `expired` is not final. A payment that lands before `match_until` still turns it `paid`, so keep
  the payment pending until then.
- `matched_by` `simulated` comes only from `POST /v1/sandbox/qris/invoices/{id}/pay` on the
  sandbox and from paying a test invoice (`POST /v1/test/qris/invoices/{id}/pay`, or Pay in the
  portal) in QRIS test mode, whose invoices are `livemode: false`. On a `livemode: true` invoice it
  means something is wrong: stop and alert a person. The check above refuses it either way.
- The refusals are `403 forbidden` (QRIS not enabled), `503 unavailable` (no account can take the
  payment right now, or every code of the amount is taken) and `429 rate_limited` (the daily cap).
  Offer the customer another way to pay.
- A Kenari Pay for GoPay merchant also gets `402 subscription_inactive` for a new reference while its
  subscription does not entitle it (`ApiError::is_subscription_inactive`). Invoices already made are
  still matched. `api.subscription()` (`Client::get_subscription`) reads the subscription, with
  `entitled` and the dates, and the `subscription.*` webhooks say when to read it again.
- The feed `GET /v1/qris/invoices` follows the cursor rule above, with `Cursor::qris_invoices` and
  at most 100 invoices a page.
- A store that sells through its own Telegram bot connects the bot once in the portal (Settings, Bot
  toko Anda). Then `telegram: Some(QrisTelegramSend::new(chat_id))` on `CreateQrisInvoice` sends the
  QRIS to the buyer's chat through that bot and edits it to `Lunas` (`Paid` with `TelegramLang::En`)
  once paid. `409 invalid_request` means no bot is connected. `QrisInvoice::telegram` says whether
  the chat got it, and a `failed` send never fails the invoice. Deliver the goods yourself once the
  invoice is creditable, as for any other.

### 8. Alipay invoices, if the merchant has an Alipay account

The merchant sells points packs that are set and priced (in CNY) in Alipay: `api.alipay_packs()`
lists them, `CreateAlipayInvoice::new(reference, customer_ref, sku_id)` asks for an invoice of one,
and the customer pays through its `purchase_url` or `qr` (which can be empty). Alipay adds the
points to the customer's balance there, and the gateway drains that balance into the customer's
invoice. A customer has one `open` invoice at a time: `api.cancel_alipay_invoice(id)` frees it.

```rust
use kenari_pay_sdk::wire::{AlipayDrain, AlipayInvoice, AlipayInvoiceStatus};

/// After an `alipay_invoice.*` webhook or a feed item: re-fetch with `api.alipay_invoice(id)` and
/// credit each drain once, keyed on its `id`, never the invoice as a whole.
fn drains_to_credit(invoice: &AlipayInvoice, live: bool) -> &[AlipayDrain] {
    if invoice.livemode != live || invoice.status != AlipayInvoiceStatus::Paid {
        return &[];
    }
    &invoice.drains
}
```

- Credit the points of each drain once per drain `id`. A second drain, or more points than
  `pack.points`, is still the customer's money: credit it to the same customer.
  `drained_points()` below `pack.points` should not happen: hold the invoice for a person.
- `expired` and `cancelled` are not final. A drain before `match_until` still turns the invoice
  `paid` (the Alipay link is never withdrawn), so keep watching it until then.
- The refusals are `409 conflict` (the customer has an open invoice), `404 not_found` (the pack is
  not on sale) and `503 unavailable` (Alipay is not available right now). Offer the customer
  another way to pay.
- The feed `GET /v1/alipay/invoices` follows the cursor rule above, with `Cursor::alipay_invoices`
  and at most 100 invoices a page.

## Tests against the gateway's own examples

`vectors/` holds byte copies of the gateway's `contract/*.json` and of
`contracts/vectors/addresses.json`. The tests decode every example into its wire type, run the 20
forwarder vectors and the webhook and attestation vectors, check the QRIS payload of each invoice
example (its CRC, and the amount it carries is `amount_due`), and refuse a tampered copy of each.
`scripts/sync-vectors.sh <kenari-pay checkout>` refreshes the copy. A language that gets an SDK
later runs the same vectors.

## License

Licensed under either of the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT license (`LICENSE-MIT`) at your option.
Copyright 2026 kenari.id.
