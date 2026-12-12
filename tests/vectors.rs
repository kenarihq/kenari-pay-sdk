//! The gateway's own examples and vectors, copied byte for byte into `vectors/`: every example
//! decodes into its wire type, the 20 forwarder vectors recompute, and a tampered copy of each
//! kind of vector is refused. `scripts/sync-vectors.sh` refreshes the copy.

use std::collections::BTreeSet;

use kenari_pay_sdk::address::forwarder::{
    address, check, checksum_address, format_address, format_salt, initcode, keccak256,
    parse_address, parse_salt, ForwarderError, MAX_FEE_BPS,
};
use kenari_pay_sdk::address::{self, pins, Expect, Refusal, Trust};
use kenari_pay_sdk::api::{Api, ApiError};
use kenari_pay_sdk::webhook;
use kenari_pay_sdk::wire::{
    Address, AddressKind, AlipayInvoice, AlipayInvoiceStatus, AlipayInvoicesPage, AlipayPacks,
    CustomerDeposits, Deposit, DepositStatus, DepositsPage, ErrorBody, EventType, Family, Keys,
    MatchedBy, Networks, PoolFile, QrisCheck, QrisCheckPayment, QrisCheckVerdict, QrisInvoice,
    QrisInvoiceStatus, QrisInvoicesPage, QrisProvider, QrisTelegramStatus, QrisWatch, Subscription,
    SubscriptionAccountStatus, SubscriptionStatus, SweepsPage, UniqueCodeMode, WebhookEvent,
};
use serde::{de::DeserializeOwned, Serialize};

const ADDRESS_EVM: &str = include_str!("../vectors/address_evm.json");
const ADDRESS_FORWARDER: &str = include_str!("../vectors/address_evm_forwarder.json");
const ADDRESSES: &str = include_str!("../vectors/addresses.json");
const ALIPAY_INVOICE: &str = include_str!("../vectors/alipay_invoice_paid.json");
const ALIPAY_PACKS: &str = include_str!("../vectors/alipay_packs.json");
const ALIPAY_PAGE: &str = include_str!("../vectors/alipay_invoices_page.json");
const ATTESTATION: &str = include_str!("../vectors/attestation_vector.json");
const DEPOSIT: &str = include_str!("../vectors/deposit_confirmed.json");
const DEPOSITS_PAGE: &str = include_str!("../vectors/deposits_page.json");
const ERROR: &str = include_str!("../vectors/error_pool_exhausted.json");
const ERROR_ALIPAY: &str = include_str!("../vectors/error_alipay_unavailable.json");
const ERROR_QRIS: &str = include_str!("../vectors/error_qris_unavailable.json");
const ERROR_QRIS_ACCOUNT: &str = include_str!("../vectors/error_qris_account_missing.json");
const ERROR_SUBSCRIPTION: &str = include_str!("../vectors/error_subscription_inactive.json");
const KEYS: &str = include_str!("../vectors/keys_list.json");
const NETWORKS: &str = include_str!("../vectors/networks.json");
const POOL_FILE: &str = include_str!("../vectors/pool_file.json");
const QRIS_CHECK: &str = include_str!("../vectors/qris_check.json");
const QRIS_INVOICE: &str = include_str!("../vectors/qris_invoice_paid.json");
const QRIS_PAGE: &str = include_str!("../vectors/qris_invoices_page.json");
const SUBSCRIPTION: &str = include_str!("../vectors/subscription.json");
const SWEEPS_PAGE: &str = include_str!("../vectors/sweeps_page.json");
const WEBHOOK_BODY: &str = include_str!("../vectors/webhook_deposit_confirmed.json");
const WEBHOOK_ALIPAY: &str = include_str!("../vectors/webhook_alipay_invoice_paid.json");
const WEBHOOK_QRIS: &str = include_str!("../vectors/webhook_qris_invoice_paid.json");
const WEBHOOK_VECTOR: &str = include_str!("../vectors/webhook_signature_vector.json");
const WEBHOOK_SUBSCRIPTION: &str = include_str!("../vectors/webhook_subscription_past_due.json");

/// Decode an example, and serialize the result back: the JSON must be the same value, so a field
/// the type dropped or renamed fails here and not at a merchant.
fn round_trip<T: DeserializeOwned + Serialize>(name: &str, text: &str) -> T {
    let parsed: T = serde_json::from_str(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let original: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        original,
        "{name} does not round-trip through the wire type"
    );
    parsed
}

#[test]
fn the_vectors_directory_is_the_contract_files_and_the_forwarder_vectors() {
    let dir = format!("{}/vectors", env!("CARGO_MANIFEST_DIR"));
    let on_disk: BTreeSet<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    let expected: BTreeSet<String> = [
        "address_evm.json",
        "address_evm_forwarder.json",
        "addresses.json",
        "alipay_invoice_paid.json",
        "alipay_invoices_page.json",
        "alipay_packs.json",
        "attestation_vector.json",
        "deposit_confirmed.json",
        "deposits_page.json",
        "error_alipay_unavailable.json",
        "error_pool_exhausted.json",
        "error_qris_account_missing.json",
        "error_qris_unavailable.json",
        "error_subscription_inactive.json",
        "keys_list.json",
        "networks.json",
        "pool_file.json",
        "qris_check.json",
        "qris_invoice_paid.json",
        "qris_invoices_page.json",
        "subscription.json",
        "sweeps_page.json",
        "webhook_alipay_invoice_paid.json",
        "webhook_deposit_confirmed.json",
        "webhook_qris_invoice_paid.json",
        "webhook_signature_vector.json",
        "webhook_subscription_past_due.json",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(
        on_disk, expected,
        "a file was added or removed, so add a test for it and list it here"
    );
    for name in &on_disk {
        let text = std::fs::read_to_string(format!("{dir}/{name}")).unwrap();
        serde_json::from_str::<serde_json::Value>(&text)
            .unwrap_or_else(|e| panic!("{name} is not JSON: {e}"));
    }
}

// ---- the examples decode ----------------------------------------------------------------------

#[test]
fn every_example_decodes_into_its_wire_type_and_round_trips() {
    let networks: Networks = round_trip("networks.json", NETWORKS);
    assert!(networks.livemode);
    assert!(networks
        .networks
        .iter()
        .any(|n| n.chain == "base" && n.family == Family::Evm));
    assert!(networks
        .networks
        .iter()
        .any(|n| n.chain == "solana" && n.family == Family::Solana));

    let pool: Address = round_trip("address_evm.json", ADDRESS_EVM);
    assert_eq!(pool.kind, Some(AddressKind::Pool));
    assert!(pool.forwarder.is_none());
    assert!(pool.key_epoch.is_some() && pool.pool_index.is_some() && pool.attestation.is_some());

    let forwarder: Address = round_trip("address_evm_forwarder.json", ADDRESS_FORWARDER);
    assert_eq!(forwarder.kind, Some(AddressKind::Forwarder));
    assert!(forwarder.forwarder.is_some());
    assert_eq!(
        (
            forwarder.key_epoch,
            forwarder.pool_index,
            forwarder.attestation
        ),
        (None, None, None)
    );
    assert!(!forwarder.livemode);

    let deposit: Deposit = round_trip("deposit_confirmed.json", DEPOSIT);
    assert_eq!(deposit.status, DepositStatus::Confirmed);
    assert_eq!(deposit.amount_units(), Some(25_000_000));
    assert_eq!(
        deposit.key,
        format!(
            "{}:{}:{}",
            deposit.chain, deposit.tx_hash, deposit.event_index
        )
    );
    assert!(deposit.livemode && !deposit.simulated);

    let page: DepositsPage = round_trip("deposits_page.json", DEPOSITS_PAGE);
    assert_eq!(page.deposits.len(), 2);
    // The second one carries every nullable field as null.
    let detected = &page.deposits[1];
    assert_eq!(detected.status, DepositStatus::Detected);
    assert_eq!(detected.family, Family::Solana);
    assert!(detected.from.is_none() && detected.block_hash.is_none());
    assert!(detected.confirmed_at.is_none());
    assert!(detected.below_minimum);
    assert_eq!(detected.amount_units(), Some(500_000));
    for d in &page.deposits {
        assert_eq!(
            d.key,
            format!("{}:{}:{}", d.chain, d.tx_hash, d.event_index)
        );
    }
    // The customer's deposits are the same objects without the cursor.
    let customer = serde_json::json!({ "deposits": page.deposits }).to_string();
    let customer: CustomerDeposits = round_trip("customer deposits", &customer);
    assert_eq!(customer.deposits.len(), 2);

    let sweeps: SweepsPage = round_trip("sweeps_page.json", SWEEPS_PAGE);
    assert_eq!(sweeps.sweeps.len(), 3);
    assert_eq!(sweeps.next_seq, 43);
    assert_eq!(sweeps.sweeps[0].amount_units(), Some(24_875_000));
    assert_eq!(sweeps.sweeps[0].fee_units(), Some(125_000));
    // The native currency item has no asset and no contract.
    assert!(sweeps.sweeps[2].asset.is_none() && sweeps.sweeps[2].contract.is_none());
    assert_eq!(sweeps.sweeps[2].decimals, 18);
    assert_eq!(sweeps.sweeps[2].amount_units(), Some(9_950_000_000_000_000));

    let keys: Keys = round_trip("keys_list.json", KEYS);
    assert_eq!(keys.keys.len(), 2);
    assert!(keys.keys[0].pool.contains_key("solana"));
    assert!(!keys.keys[1].pool.contains_key("solana"));

    let file: PoolFile = round_trip("pool_file.json", POOL_FILE);
    assert_eq!(file.version, 2);
    assert_eq!(file.entries.len(), 2);

    let error: ErrorBody = round_trip("error_pool_exhausted.json", ERROR);
    assert_eq!(error.error.code, "pool_exhausted");

    let event: WebhookEvent = round_trip("webhook_deposit_confirmed.json", WEBHOOK_BODY);
    assert_eq!(event.event_type, EventType::DepositConfirmed);
    let refs = event.deposit.as_ref().unwrap();
    assert_eq!(refs.key, deposit.key);
    assert_eq!(refs.deposit_id, deposit.id);
    assert_eq!(refs.seq, deposit.seq);
}

// ---- the QRIS examples ------------------------------------------------------------------------

/// The EMVCo TLV objects of a QRIS payload, in order: a two digit tag, a two digit length, the
/// value. Written here from the format, so the examples are checked by code that is not the
/// gateway's.
fn tlv(payload: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = payload;
    while !rest.is_empty() {
        assert!(rest.len() >= 4, "a truncated TLV head in {payload}");
        let (tag, after) = rest.split_at(2);
        let (len, after) = after.split_at(2);
        let len: usize = len.parse().unwrap();
        assert!(after.len() >= len, "a truncated TLV value in {payload}");
        let (value, after) = after.split_at(len);
        out.push((tag.to_string(), value.to_string()));
        rest = after;
    }
    out
}

/// CRC-16/CCITT-FALSE: poly 0x1021, init 0xFFFF, no reflection, no final xor.
fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xffff;
    for byte in data {
        crc ^= u16::from(*byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// A dynamic QRIS payload that carries `amount_due`: a valid CRC over everything up to and with
/// `6304`, point of initiation `12`, tag 54 the amount in plain digits, the tags ascending.
fn assert_dynamic_qris_of(invoice: &QrisInvoice) {
    let payload = &invoice.qris;
    assert_eq!(
        crc16(b"123456789"),
        0x29b1,
        "the CRC-16/CCITT-FALSE check value"
    );
    let (body, crc) = payload.split_at(payload.len() - 4);
    assert!(body.ends_with("6304"), "{}: tag 63 is last", invoice.id);
    assert_eq!(
        crc,
        format!("{:04X}", crc16(body.as_bytes())),
        "{}: CRC",
        invoice.id
    );
    let objects = tlv(payload);
    let tags: Vec<&str> = objects.iter().map(|(t, _)| t.as_str()).collect();
    let mut sorted = tags.clone();
    sorted.sort();
    assert_eq!(tags, sorted, "{}: tags ascending", invoice.id);
    let value = |tag: &str| {
        objects
            .iter()
            .find(|(t, _)| t == tag)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(value("00"), Some("01"));
    assert_eq!(value("01"), Some("12"), "{}: dynamic", invoice.id);
    assert_eq!(value("53"), Some("360"), "{}: rupiah", invoice.id);
    assert_eq!(value("58"), Some("ID"));
    assert_eq!(
        value("54"),
        Some(invoice.amount_due.to_string().as_str()),
        "{}: the amount is amount_due",
        invoice.id
    );
    assert_eq!(value("59"), Some("KENARI SANDBOX"));
    // The static QRIS of the brief is the same payload with tag 01 `11` and no tag 54.
    let static_qris = "00020101021126660014ID.CO.QRIS.WWW01189360091400000000010215ID10290000000010303UMI5204573453033605802ID5914KENARI SANDBOX6007JAKARTA6105101106304D485";
    let (static_body, static_crc) = static_qris.split_at(static_qris.len() - 4);
    assert_eq!(static_crc, format!("{:04X}", crc16(static_body.as_bytes())));
    let without_amount: Vec<(String, String)> = objects
        .iter()
        .filter(|(t, _)| t != "54" && t != "63")
        .map(|(t, v)| {
            if t == "01" {
                (t.clone(), "11".to_string())
            } else {
                (t.clone(), v.clone())
            }
        })
        .collect();
    let static_objects: Vec<(String, String)> = tlv(static_qris)
        .into_iter()
        .filter(|(t, _)| t != "63")
        .collect();
    assert_eq!(
        without_amount, static_objects,
        "{}: made from the static QRIS",
        invoice.id
    );
}

#[test]
fn the_qris_examples_decode_round_trip_and_agree_with_each_other() {
    let invoice: QrisInvoice = round_trip("qris_invoice_paid.json", QRIS_INVOICE);
    assert_eq!(invoice.status, QrisInvoiceStatus::Paid);
    assert_eq!(invoice.matched_by, Some(MatchedBy::Feed));
    assert_eq!(invoice.unique_code_mode, UniqueCodeMode::Add);
    assert_eq!(
        invoice.amount_due,
        invoice.base_amount + i64::from(invoice.unique_code)
    );
    assert!(invoice.unique_code <= 999);
    assert_eq!(invoice.provider, QrisProvider::Gopay);
    assert!(invoice.paid_exactly());
    assert!(invoice.livemode);
    assert!(invoice.created_at < invoice.expires_at && invoice.expires_at < invoice.match_until);
    assert_eq!(invoice.payer_issuer.as_deref(), Some("DANA"));
    // It was never watched by a payment check: the field is there, and null.
    assert_eq!(invoice.watch_until, None);
    assert!(QRIS_INVOICE.contains("\"watch_until\": null"));
    // The example was paid twice: one repeat of exactly amount_due, after the first payment and
    // inside the window, not reversed.
    assert_eq!(invoice.repeat_payments.len(), 1);
    let repeat = &invoice.repeat_payments[0];
    assert_eq!(repeat.amount, invoice.amount_due);
    assert_eq!(repeat.reversed_at, None);
    assert_eq!(repeat.issuer.as_deref(), Some("DANA"));
    assert!(invoice.paid_at.unwrap() <= repeat.paid_at && repeat.paid_at <= invoice.match_until);
    assert!(repeat.creditable_for(&invoice));
    assert_dynamic_qris_of(&invoice);

    let page: QrisInvoicesPage = round_trip("qris_invoices_page.json", QRIS_PAGE);
    assert_eq!(page.invoices.len(), 2);
    assert_eq!((page.next_seq, page.has_more), (43, false));
    assert_eq!(
        page.invoices[0], invoice,
        "the page holds the single example"
    );
    // The second one is open and carries every nullable field as null.
    let open = &page.invoices[1];
    assert_eq!(open.status, QrisInvoiceStatus::Open);
    assert_eq!(open.provider, QrisProvider::Gopay);
    assert_eq!(
        (
            &open.paid_at,
            &open.paid_amount,
            &open.payer_issuer,
            &open.matched_by
        ),
        (&None, &None, &None, &None)
    );
    assert!(!open.paid_exactly());
    assert!(open.repeat_payments.is_empty());
    assert_eq!(open.watch_until, None);
    assert_eq!(open.unique_code_mode, UniqueCodeMode::Add);
    assert_eq!(
        open.amount_due,
        open.base_amount + i64::from(open.unique_code)
    );
    assert_eq!(page.next_seq, page.invoices.last().unwrap().seq);
    for invoice in &page.invoices {
        assert_dynamic_qris_of(invoice);
    }

    let event: WebhookEvent = round_trip("webhook_qris_invoice_paid.json", WEBHOOK_QRIS);
    assert_eq!(event.event_type, EventType::QrisInvoicePaid);
    assert_eq!(event.deposit, None);
    let refs = event.qris_invoice.as_ref().unwrap();
    assert_eq!(refs.invoice_id, invoice.id);
    assert_eq!(refs.reference, invoice.reference);
    assert_eq!(refs.seq, invoice.seq);
    // The body says the invoice's mode. A test invoice's body says false, and a body with no
    // `livemode` (another type, an older gateway) decodes with None and serializes without it.
    assert_eq!(event.livemode, Some(invoice.livemode));
    let test_body = WEBHOOK_QRIS.replace("\"livemode\":true", "\"livemode\":false");
    let test_event: WebhookEvent = round_trip("a test invoice's webhook", &test_body);
    assert_eq!(test_event.livemode, Some(false));
    let old_body = WEBHOOK_QRIS.replace("\"livemode\":true,", "");
    let old_event: WebhookEvent = round_trip("a webhook of an older gateway", &old_body);
    assert_eq!(old_event.livemode, None);
    assert_eq!(old_event.qris_invoice, event.qris_invoice);

    let error: ErrorBody = round_trip("error_qris_unavailable.json", ERROR_QRIS);
    assert_eq!(error.error.code, "unavailable");
    assert_eq!(
        Api::decode::<QrisInvoice>(503, ERROR_QRIS.as_bytes()),
        Err(ApiError::Status {
            code: 503,
            error_code: Some("unavailable".into())
        })
    );
}

#[test]
fn a_qris_invoice_without_livemode_or_with_another_paid_amount_is_not_creditable() {
    for required in [
        "livemode",
        "provider",
        "status",
        "amount_due",
        "unique_code",
    ] {
        let mut value: serde_json::Value = serde_json::from_str(QRIS_INVOICE).unwrap();
        value.as_object_mut().unwrap().remove(required);
        assert!(
            serde_json::from_value::<QrisInvoice>(value).is_err(),
            "{required} is required"
        );
    }

    let mut invoice: QrisInvoice = serde_json::from_str(QRIS_INVOICE).unwrap();
    assert!(invoice.paid_exactly());
    invoice.paid_amount = Some(invoice.amount_due - 1);
    assert!(!invoice.paid_exactly(), "underpaid");
    invoice.paid_amount = Some(invoice.amount_due + 1);
    assert!(!invoice.paid_exactly(), "overpaid");
    invoice.paid_amount = None;
    assert!(!invoice.paid_exactly(), "no amount");
    invoice.paid_amount = Some(invoice.amount_due);
    for status in [
        QrisInvoiceStatus::Open,
        QrisInvoiceStatus::Expired,
        QrisInvoiceStatus::Unknown,
    ] {
        invoice.status = status;
        assert!(!invoice.paid_exactly(), "{status:?}");
    }

    // A status, a match or a provider this SDK does not know still decodes, as `Unknown`.
    let text = QRIS_INVOICE
        .replace("\"status\": \"paid\"", "\"status\": \"refunded\"")
        .replace("\"matched_by\": \"feed\"", "\"matched_by\": \"guess\"")
        .replace("\"provider\": \"gopay\"", "\"provider\": \"ovo\"");
    for word in ["refunded", "guess", "ovo"] {
        assert!(text.contains(word), "the {word} replacement took");
    }
    let invoice: QrisInvoice = serde_json::from_str(&text).unwrap();
    assert_eq!(invoice.status, QrisInvoiceStatus::Unknown);
    assert_eq!(invoice.matched_by, Some(MatchedBy::Unknown));
    assert_eq!(invoice.provider, QrisProvider::Unknown);
    assert!(!invoice.paid_exactly());
    // A provider the SDK does not know leaves a paid invoice creditable: the status decides.
    let text = QRIS_INVOICE.replace("\"provider\": \"gopay\"", "\"provider\": \"ovo\"");
    let invoice: QrisInvoice = serde_json::from_str(&text).unwrap();
    assert_eq!(invoice.provider, QrisProvider::Unknown);
    assert!(invoice.paid_exactly());

    // A unique code of 0 is a code like any other: the amount due is the base amount.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_INVOICE).unwrap();
    value["unique_code"] = 0.into();
    value["amount_due"] = 50_000.into();
    value["paid_amount"] = 50_000.into();
    let invoice: QrisInvoice = serde_json::from_value(value).unwrap();
    assert_eq!(invoice.unique_code, 0);
    assert!(invoice.paid_exactly());
    // A gateway before the code mode sends no `unique_code_mode`: the invoice reads as `Add`.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_INVOICE).unwrap();
    value.as_object_mut().unwrap().remove("unique_code_mode");
    let older: QrisInvoice = serde_json::from_value(value).unwrap();
    assert_eq!(older.unique_code_mode, UniqueCodeMode::Add);
    assert_eq!(
        older,
        serde_json::from_str::<QrisInvoice>(QRIS_INVOICE).unwrap()
    );
    // A code taken off the base: the amount due is below the base amount.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_INVOICE).unwrap();
    value["unique_code_mode"] = "subtract".into();
    value["amount_due"] = 49_877.into();
    value["paid_amount"] = 49_877.into();
    let invoice: QrisInvoice = serde_json::from_value(value).unwrap();
    assert_eq!(invoice.unique_code_mode, UniqueCodeMode::Subtract);
    assert_eq!(
        invoice.amount_due,
        invoice.base_amount - i64::from(invoice.unique_code)
    );
    assert!(invoice.paid_exactly());
    // A mode this SDK does not know is not read as either.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_INVOICE).unwrap();
    value["unique_code_mode"] = "minus".into();
    assert!(serde_json::from_value::<QrisInvoice>(value).is_err());
    // A negative code is not a code.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_INVOICE).unwrap();
    value["unique_code"] = (-1).into();
    assert!(serde_json::from_value::<QrisInvoice>(value).is_err());
}

#[test]
fn the_qris_check_example_decodes_round_trips_and_says_every_field() {
    let check: QrisCheck = round_trip("qris_check.json", QRIS_CHECK);
    assert_eq!(
        check,
        serde_json::from_str::<QrisCheck>(QRIS_CHECK).unwrap(),
        "decodes the same twice"
    );

    // The invoice: an expired one the check started watching.
    let invoice = &check.invoice;
    assert_eq!(invoice.id, "qri_01M67Z7W1BDKHPGWCSQPA5Q8Y4");
    assert_eq!(invoice.reference, "pay_01M67Z6QZ4R2K8N5T7V9X1B3D5");
    assert_eq!(invoice.customer_ref, "usr_acc_7f3a");
    assert_eq!(invoice.provider, QrisProvider::Gopay);
    assert_eq!(invoice.status, QrisInvoiceStatus::Expired);
    assert_eq!(invoice.base_amount, 197_010);
    assert_eq!(invoice.unique_code, 0);
    assert_eq!(invoice.unique_code_mode, UniqueCodeMode::Subtract);
    assert_eq!(invoice.amount_due, 197_010);
    assert_eq!(
        invoice.amount_due,
        invoice.base_amount - i64::from(invoice.unique_code)
    );
    assert_eq!(invoice.created_at, 1_793_416_491);
    assert_eq!(invoice.expires_at, 1_793_417_391);
    assert_eq!(invoice.match_until, 1_793_420_991);
    assert_eq!(invoice.watch_until, Some(1_793_516_520));
    assert!(invoice.created_at < invoice.expires_at && invoice.expires_at < invoice.match_until);
    // The watch runs past the late window, and never past the invoice's third day.
    assert!(invoice.match_until < invoice.watch_until.unwrap());
    assert!(invoice.watch_until.unwrap() <= invoice.created_at + 3 * 86_400);
    assert_eq!(
        (
            &invoice.paid_at,
            &invoice.paid_amount,
            &invoice.payer_issuer,
            &invoice.matched_by
        ),
        (&None, &None, &None, &None)
    );
    assert!(invoice.repeat_payments.is_empty());
    assert_eq!(invoice.seq, 4211);
    assert!(invoice.livemode);
    assert!(!invoice.paid_exactly());
    assert_dynamic_qris_of(invoice);

    // The verdict, the payment, the watch and the read.
    assert_eq!(check.verdict, QrisCheckVerdict::NotFound);
    assert_eq!(check.payment, None);
    assert_eq!(check.watch, QrisWatch::Started);
    assert!(check.read.fresh);
    assert_eq!(check.read.read_at, Some(1_793_430_120));
    assert_eq!(check.read.covered_until, Some(1_793_430_120));
    assert!(!check.read.feed_failing);
    // The read ran after the invoice's window closed, and inside the watch.
    assert!(invoice.match_until < check.read.read_at.unwrap());
    assert!(check.read.read_at.unwrap() <= invoice.watch_until.unwrap());

    // A paid verdict carries the feed row, and it round trips with every field.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_CHECK).unwrap();
    value["verdict"] = "paid".into();
    value["watch"] = "not_needed".into();
    value["payment"] = serde_json::json!({
        "feed_tx_id": "A120251031093000abc",
        "amount": 197_010,
        "issuer": "DANA",
        "status": "settlement",
        "transaction_time": 1_793_425_000,
    });
    let paid: QrisCheck = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(paid.verdict, QrisCheckVerdict::Paid);
    assert_eq!(paid.watch, QrisWatch::NotNeeded);
    assert_eq!(
        paid.payment,
        Some(QrisCheckPayment {
            feed_tx_id: "A120251031093000abc".into(),
            amount: 197_010,
            issuer: Some("DANA".into()),
            status: "settlement".into(),
            transaction_time: 1_793_425_000,
        })
    );
    assert_eq!(serde_json::to_value(&paid).unwrap(), value);
    // An issuer the feed does not name is null.
    value["payment"]["issuer"] = serde_json::Value::Null;
    let paid: QrisCheck = serde_json::from_value(value).unwrap();
    assert_eq!(paid.payment.unwrap().issuer, None);

    // A read that never ran gives nulls.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_CHECK).unwrap();
    value["verdict"] = "cannot_read".into();
    value["read"] = serde_json::json!({
        "fresh": false, "read_at": null, "covered_until": null, "feed_failing": true
    });
    let unread: QrisCheck = serde_json::from_value(value).unwrap();
    assert_eq!(unread.verdict, QrisCheckVerdict::CannotRead);
    assert_eq!(
        (
            unread.read.fresh,
            unread.read.read_at,
            unread.read.covered_until,
            unread.read.feed_failing
        ),
        (false, None, None, true)
    );

    // A verdict or a watch this SDK does not know decodes as `Unknown`, and a field it does not
    // know is ignored.
    let mut value: serde_json::Value = serde_json::from_str(QRIS_CHECK).unwrap();
    value["verdict"] = "pending".into();
    value["watch"] = "paused".into();
    value["added_by_a_newer_gateway"] = serde_json::json!({"a": 1});
    value["read"]["also_new"] = true.into();
    let newer: QrisCheck = serde_json::from_value(value).unwrap();
    assert_eq!(newer.verdict, QrisCheckVerdict::Unknown);
    assert_eq!(newer.watch, QrisWatch::Unknown);
    assert_eq!(newer.invoice, check.invoice);

    // The parts the wire always carries are required.
    for required in ["invoice", "verdict", "watch", "read"] {
        let mut value: serde_json::Value = serde_json::from_str(QRIS_CHECK).unwrap();
        value.as_object_mut().unwrap().remove(required);
        assert!(
            serde_json::from_value::<QrisCheck>(value).is_err(),
            "{required} is required"
        );
    }
    for required in ["fresh", "feed_failing"] {
        let mut value: serde_json::Value = serde_json::from_str(QRIS_CHECK).unwrap();
        value["read"].as_object_mut().unwrap().remove(required);
        assert!(
            serde_json::from_value::<QrisCheck>(value).is_err(),
            "read.{required} is required"
        );
    }
}

#[test]
fn a_qris_invoice_sent_through_a_store_bot_says_what_became_of_the_send() {
    // The example was made without `telegram`: the field is absent, reads as `None` and stays out
    // when written back, so the example still round trips byte for byte.
    let plain: QrisInvoice = serde_json::from_str(QRIS_INVOICE).unwrap();
    assert!(!QRIS_INVOICE.contains("\"telegram\""));
    assert_eq!(plain.telegram, None);
    assert!(serde_json::to_value(&plain)
        .unwrap()
        .get("telegram")
        .is_none());

    // One made with `telegram` carries the chat and the send's status, a word the SDK does not
    // know included. The status never decides the invoice.
    for (word, status) in [
        ("pending", QrisTelegramStatus::Pending),
        ("sent", QrisTelegramStatus::Sent),
        ("failed", QrisTelegramStatus::Failed),
        ("queued", QrisTelegramStatus::Unknown),
    ] {
        let mut value: serde_json::Value = serde_json::from_str(QRIS_INVOICE).unwrap();
        value["telegram"] = serde_json::json!({"chat_id": -1001234567890_i64, "status": word});
        let invoice: QrisInvoice = serde_json::from_value(value).unwrap();
        let telegram = invoice.telegram.clone().unwrap();
        assert_eq!(telegram.chat_id, -1_001_234_567_890);
        assert_eq!(telegram.status, status);
        assert_eq!(invoice.paid_exactly(), plain.paid_exactly(), "{word}");
        if status != QrisTelegramStatus::Unknown {
            assert_eq!(status.as_str(), word);
            let back = serde_json::to_value(&invoice).unwrap();
            assert_eq!(back["telegram"]["status"], word);
        }
    }
}

#[test]
fn a_qris_invoice_the_merchant_linked_in_its_portal_reads_as_merchant() {
    // `merchant`: the merchant linked a held payment to the invoice by hand. Of the exact amount it
    // is creditable as any paid invoice, of another amount it is held for a person.
    let text = QRIS_INVOICE.replace("\"matched_by\": \"feed\"", "\"matched_by\": \"merchant\"");
    assert!(text.contains("\"merchant\""), "the replacement took");
    let mut invoice: QrisInvoice = serde_json::from_str(&text).unwrap();
    assert_eq!(invoice.matched_by, Some(MatchedBy::Merchant));
    assert_eq!(MatchedBy::Merchant.as_str(), "merchant");
    assert!(invoice.paid_exactly());
    invoice.paid_amount = Some(invoice.amount_due - 1);
    assert!(!invoice.paid_exactly());
}

#[test]
fn a_tampered_qris_payload_fails_the_crc() {
    let invoice: QrisInvoice = serde_json::from_str(QRIS_INVOICE).unwrap();
    let tampered = invoice.qris.replace("540550123", "540550124");
    assert_ne!(tampered, invoice.qris);
    let (body, crc) = tampered.split_at(tampered.len() - 4);
    assert_ne!(crc, format!("{:04X}", crc16(body.as_bytes())));
}

// ---- the Alipay examples ----------------------------------------------------------------------

#[test]
fn the_alipay_examples_decode_round_trip_and_agree_with_each_other() {
    let packs: AlipayPacks = round_trip("alipay_packs.json", ALIPAY_PACKS);
    assert!(packs.available);
    assert_eq!(packs.packs.len(), 2);
    for pack in &packs.packs {
        assert_eq!(pack.currency, "CNY");
        assert!(pack.points > 0, "{}", pack.sku_id);
        // The price is Alipay's decimal text, kept as it is.
        let (whole, cents) = pack.price.split_once('.').unwrap();
        assert!(!whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit()));
        assert!(cents.len() == 2 && cents.bytes().all(|b| b.is_ascii_digit()));
    }

    let invoice: AlipayInvoice = round_trip("alipay_invoice_paid.json", ALIPAY_INVOICE);
    assert_eq!(invoice.status, AlipayInvoiceStatus::Paid);
    assert!(invoice.livemode);
    assert!(invoice.id.starts_with("ali_"));
    assert!(invoice.created_at < invoice.expires_at && invoice.expires_at < invoice.match_until);
    // The pack it sells is one on sale in the packs example.
    assert!(packs.packs.contains(&invoice.pack), "{:?}", invoice.pack);
    // One drain of exactly the pack's points, and `paid_points` and `paid_at` agree with it.
    assert_eq!(invoice.drains.len(), 1);
    let drain = &invoice.drains[0];
    assert!(drain.id.starts_with("ald_"));
    assert_eq!(drain.points, invoice.pack.points);
    assert_eq!(invoice.paid_points, Some(invoice.drained_points()));
    assert_eq!(invoice.drained_points(), invoice.pack.points);
    assert_eq!(invoice.paid_at, Some(drain.drained_at));
    assert!(invoice.created_at <= drain.drained_at && drain.drained_at <= invoice.match_until);
    assert!(!invoice.purchase_url.is_empty() && !invoice.qr.is_empty());

    let page: AlipayInvoicesPage = round_trip("alipay_invoices_page.json", ALIPAY_PAGE);
    assert_eq!(page.invoices.len(), 2);
    assert_eq!((page.next_seq, page.has_more), (43, false));
    assert_eq!(
        page.invoices[0], invoice,
        "the page holds the single example"
    );
    // The second one is open: nothing drained, the paid fields null, and an empty QR is allowed.
    let open = &page.invoices[1];
    assert_eq!(open.status, AlipayInvoiceStatus::Open);
    assert!(open.drains.is_empty());
    assert_eq!((open.paid_at, open.paid_points), (None, None));
    assert_eq!(open.drained_points(), 0);
    assert_eq!(open.qr, "");
    assert!(!open.purchase_url.is_empty());
    assert!(packs.packs.contains(&open.pack), "{:?}", open.pack);
    assert_ne!(open.customer_ref, invoice.customer_ref);
    assert_eq!(page.next_seq, page.invoices.last().unwrap().seq);
    for invoice in &page.invoices {
        assert_eq!(invoice.paid_points.unwrap_or(0), invoice.drained_points());
    }

    let event: WebhookEvent = round_trip("webhook_alipay_invoice_paid.json", WEBHOOK_ALIPAY);
    assert_eq!(event.event_type, EventType::AlipayInvoicePaid);
    assert!(event.event_type.is_alipay_invoice());
    assert_eq!((&event.deposit, &event.qris_invoice), (&None, &None));
    let refs = event.alipay_invoice.as_ref().unwrap();
    assert_eq!(refs.invoice_id, invoice.id);
    assert_eq!(refs.reference, invoice.reference);
    assert_eq!(refs.seq, invoice.seq);
    assert_eq!(event.created_at, invoice.paid_at.unwrap());

    let error: ErrorBody = round_trip("error_alipay_unavailable.json", ERROR_ALIPAY);
    assert_eq!(error.error.code, "unavailable");
    for status in [200, 201] {
        assert!(Api::decode::<AlipayInvoice>(status, ALIPAY_INVOICE.as_bytes()).is_ok());
    }
    assert_eq!(
        Api::decode::<AlipayInvoice>(503, ERROR_ALIPAY.as_bytes()),
        Err(ApiError::Status {
            code: 503,
            error_code: Some("unavailable".into())
        })
    );
}

#[test]
fn an_alipay_invoice_without_its_required_fields_does_not_decode() {
    for required in [
        "livemode",
        "status",
        "pack",
        "reference",
        "customer_ref",
        "seq",
        "match_until",
    ] {
        let mut value: serde_json::Value = serde_json::from_str(ALIPAY_INVOICE).unwrap();
        value.as_object_mut().unwrap().remove(required);
        assert!(
            serde_json::from_value::<AlipayInvoice>(value).is_err(),
            "{required} is required"
        );
    }
    for required in ["sku_id", "points", "price", "currency"] {
        let mut value: serde_json::Value = serde_json::from_str(ALIPAY_INVOICE).unwrap();
        value["pack"].as_object_mut().unwrap().remove(required);
        assert!(
            serde_json::from_value::<AlipayInvoice>(value).is_err(),
            "pack.{required} is required"
        );
    }
    for required in ["id", "points", "drained_at"] {
        let mut value: serde_json::Value = serde_json::from_str(ALIPAY_INVOICE).unwrap();
        value["drains"][0].as_object_mut().unwrap().remove(required);
        assert!(
            serde_json::from_value::<AlipayInvoice>(value).is_err(),
            "drains[].{required} is required"
        );
    }
    // A price is text, never a number that could lose its cents.
    let mut value: serde_json::Value = serde_json::from_str(ALIPAY_PACKS).unwrap();
    value["packs"][0]["price"] = 22.5.into();
    assert!(serde_json::from_value::<AlipayPacks>(value).is_err());
    // `available` is required, and packs that are not there read as none.
    assert!(serde_json::from_str::<AlipayPacks>(r#"{"packs":[]}"#).is_err());
    let closed: AlipayPacks = serde_json::from_str(r#"{"available":false}"#).unwrap();
    assert!(!closed.available && closed.packs.is_empty());

    // A status this SDK does not know still decodes, as `Unknown`, with its drains.
    let text = ALIPAY_INVOICE.replace("\"status\": \"paid\"", "\"status\": \"draining\"");
    assert!(text.contains("draining"), "the replacement took");
    let invoice: AlipayInvoice = serde_json::from_str(&text).unwrap();
    assert_eq!(invoice.status, AlipayInvoiceStatus::Unknown);
    assert_eq!(invoice.drained_points(), 100_000);
    // A cancelled invoice is a word of its own.
    let text = ALIPAY_INVOICE.replace("\"status\": \"paid\"", "\"status\": \"cancelled\"");
    let invoice: AlipayInvoice = serde_json::from_str(&text).unwrap();
    assert_eq!(invoice.status, AlipayInvoiceStatus::Cancelled);
}

#[test]
fn the_pool_file_entries_verify_under_the_vector_key() {
    let file: PoolFile = serde_json::from_str(POOL_FILE).unwrap();
    let vector: serde_json::Value = serde_json::from_str(ATTESTATION).unwrap();
    assert_eq!(
        file.attest_pubkey,
        vector["attest_pubkey_hex"].as_str().unwrap()
    );
    for entry in &file.entries {
        assert!(
            address::verify_attestation(
                &file.attest_pubkey,
                file.key_epoch,
                file.family,
                entry.pool_index,
                &entry.address,
                &entry.attestation
            ),
            "pool_file.json entry {} must verify",
            entry.pool_index
        );
    }
}

// ---- the 20 forwarder vectors ----------------------------------------------------------------

#[derive(Debug, serde::Deserialize)]
struct Vector {
    factory: String,
    implementation: String,
    payout: String,
    fee_bps: u16,
    salt: String,
    address: String,
}

fn vectors() -> Vec<Vector> {
    serde_json::from_str(ADDRESSES).expect("the vectors file parses")
}

#[test]
fn there_are_twenty_vectors_over_two_factories_and_the_fee_range() {
    let v = vectors();
    assert_eq!(v.len(), 20);
    let factories: BTreeSet<&str> = v.iter().map(|x| x.factory.as_str()).collect();
    assert_eq!(factories.len(), 2);
    assert!(v.iter().any(|x| x.fee_bps == 0));
    assert!(v.iter().any(|x| x.fee_bps == MAX_FEE_BPS));
}

#[test]
fn every_forwarder_vector_recomputes() {
    for (n, v) in vectors().iter().enumerate() {
        let factory = parse_address(&v.factory).unwrap();
        let implementation = parse_address(&v.implementation).unwrap();
        let payout = parse_address(&v.payout).unwrap();
        let salt = parse_salt(&v.salt).unwrap_or_else(|| panic!("vector {n}: bad salt"));
        let got = address(&factory, &implementation, &payout, v.fee_bps, &salt)
            .unwrap_or_else(|e| panic!("vector {n}: {e}"));
        // The file spells addresses with the EIP-55 checksum, so the text compares as it is.
        assert_eq!(checksum_address(&got), v.address, "vector {n}");
        assert_eq!(
            format_address(&got),
            v.address.to_ascii_lowercase(),
            "vector {n}"
        );
        assert_eq!(parse_address(&v.address).unwrap(), got, "vector {n}");
        assert_eq!(checksum_address(&factory), v.factory, "vector {n}");
        assert_eq!(
            checksum_address(&implementation),
            v.implementation,
            "vector {n}"
        );
        assert_eq!(checksum_address(&payout), v.payout, "vector {n}");
        assert_eq!(
            format_salt(&salt),
            v.salt.to_ascii_lowercase(),
            "vector {n}"
        );
    }
}

#[test]
fn a_changed_input_changes_the_address_of_every_vector() {
    for (n, v) in vectors().iter().enumerate() {
        let factory = parse_address(&v.factory).unwrap();
        let implementation = parse_address(&v.implementation).unwrap();
        let payout = parse_address(&v.payout).unwrap();
        let salt = parse_salt(&v.salt).unwrap();
        let expected = parse_address(&v.address).unwrap();

        let mut other = salt;
        other[31] ^= 1;
        assert_ne!(
            address(&factory, &implementation, &payout, v.fee_bps, &other).unwrap(),
            expected,
            "salt {n}"
        );
        let mut other = payout;
        other[19] ^= 1;
        if other.iter().any(|b| *b != 0) {
            assert_ne!(
                address(&factory, &implementation, &other, v.fee_bps, &salt).unwrap(),
                expected,
                "payout {n}"
            );
        }
        let mut other = factory;
        other[0] ^= 1;
        assert_ne!(
            address(&other, &implementation, &payout, v.fee_bps, &salt).unwrap(),
            expected,
            "factory {n}"
        );
        let mut other = implementation;
        other[0] ^= 1;
        assert_ne!(
            address(&factory, &other, &payout, v.fee_bps, &salt).unwrap(),
            expected,
            "implementation {n}"
        );
        let fee = if v.fee_bps == 0 { 1 } else { v.fee_bps - 1 };
        assert_ne!(
            address(&factory, &implementation, &payout, fee, &salt).unwrap(),
            expected,
            "fee {n}"
        );
    }
}

#[test]
fn the_address_is_the_create2_of_the_initcode_hash() {
    // Written out by hand from the formula, so the function and the formula cannot drift apart.
    let v = &vectors()[2];
    let factory = parse_address(&v.factory).unwrap();
    let implementation = parse_address(&v.implementation).unwrap();
    let payout = parse_address(&v.payout).unwrap();
    let salt = parse_salt(&v.salt).unwrap();
    let code = initcode(&implementation, &payout, v.fee_bps);
    let mut args = payout.to_vec();
    args.extend_from_slice(&v.fee_bps.to_be_bytes());
    assert!(code.ends_with(&args));
    assert_eq!(&code[..3], &[0x61, 0x00, 0x43]);
    let mut buf = vec![0xffu8];
    buf.extend_from_slice(&factory);
    buf.extend_from_slice(&salt);
    buf.extend_from_slice(&keccak256(&code));
    let hash = keccak256(&buf);
    assert_eq!(&hash[12..], &parse_address(&v.address).unwrap());
}

#[test]
fn the_refusals_match_the_factory() {
    let v = &vectors()[0];
    let factory = parse_address(&v.factory).unwrap();
    let implementation = parse_address(&v.implementation).unwrap();
    let payout = parse_address(&v.payout).unwrap();
    let salt = parse_salt(&v.salt).unwrap();
    assert_eq!(
        address(&factory, &implementation, &payout, MAX_FEE_BPS + 1, &salt),
        Err(ForwarderError::FeeTooHigh(MAX_FEE_BPS + 1))
    );
    assert_eq!(
        address(&factory, &implementation, &[0u8; 20], 50, &salt),
        Err(ForwarderError::ZeroPayout)
    );
    assert_eq!(check(&payout, MAX_FEE_BPS), Ok(()));
    assert!(check(&payout, MAX_FEE_BPS + 1).is_err());
    assert!(check(&[0u8; 20], 0).is_err());
}

#[test]
fn the_forwarder_example_recomputes_from_its_own_block() {
    let example: Address = serde_json::from_str(ADDRESS_FORWARDER).unwrap();
    let block = example.forwarder.unwrap();
    let computed = address(
        &parse_address(&block.factory).unwrap(),
        &parse_address(&block.implementation).unwrap(),
        &parse_address(&block.payout).unwrap(),
        block.fee_bps,
        &parse_salt(&block.salt).unwrap(),
    )
    .unwrap();
    assert_eq!(format_address(&computed), example.address);
}

// ---- a tampered copy of each vector is refused -------------------------------------------------

#[test]
fn a_tampered_copy_of_each_vector_is_refused() {
    // Forwarder vectors: the same inputs with the address of the vector changed.
    for (n, v) in vectors().iter().enumerate() {
        let factory = parse_address(&v.factory).unwrap();
        let implementation = parse_address(&v.implementation).unwrap();
        let payout = parse_address(&v.payout).unwrap();
        let salt = parse_salt(&v.salt).unwrap();
        let computed = address(&factory, &implementation, &payout, v.fee_bps, &salt).unwrap();
        let mut tampered = parse_address(&v.address).unwrap();
        tampered[10] ^= 0x01;
        assert_ne!(computed, tampered, "vector {n} tampered");
    }

    // The forwarder example file: a changed salt and a changed address are refused by the check.
    let trust = Trust::new()
        .chains(Family::Evm, ["base-sepolia"])
        .pin("base-sepolia", pins::BASE_SEPOLIA)
        .payouts(Family::Evm, ["0xeb1aaeefe4370f06e25bc4bf41e6dc3807fa6dc1"])
        .unwrap();
    let example: Address = serde_json::from_str(ADDRESS_FORWARDER).unwrap();
    let expect = Expect::new(&example.customer_ref, example.family, example.livemode);
    assert!(address::verify(&example, &expect, &trust).is_ok());
    let mut bad_salt = example.clone();
    let salt = bad_salt.forwarder.as_ref().unwrap().salt.clone();
    bad_salt.forwarder.as_mut().unwrap().salt = format!("{}1", &salt[..salt.len() - 1]);
    assert_eq!(
        address::verify(&bad_salt, &expect, &trust),
        Err(Refusal::AddressMismatch)
    );
    let mut bad_address = example.clone();
    bad_address.address = format!("{}1", &example.address[..example.address.len() - 1]);
    assert_eq!(
        address::verify(&bad_address, &expect, &trust),
        Err(Refusal::AddressMismatch)
    );

    // The pool example file: a changed attestation and a changed address are refused.
    let vector: serde_json::Value = serde_json::from_str(ATTESTATION).unwrap();
    let pool_trust = Trust::new()
        .attest_key(1, vector["attest_pubkey_hex"].as_str().unwrap())
        .unwrap();
    let pool: Address = serde_json::from_str(ADDRESS_EVM).unwrap();
    let expect = Expect::new(&pool.customer_ref, pool.family, pool.livemode);
    assert!(address::verify(&pool, &expect, &pool_trust).is_ok());
    let mut bad_sig = pool.clone();
    let sig = bad_sig.attestation.clone().unwrap();
    bad_sig.attestation = Some(format!("{}0", &sig[..sig.len() - 1]));
    if bad_sig.attestation == pool.attestation {
        bad_sig.attestation = Some(format!("{}1", &sig[..sig.len() - 1]));
    }
    assert_eq!(
        address::verify(&bad_sig, &expect, &pool_trust),
        Err(Refusal::Attestation)
    );
    let mut bad_address = pool.clone();
    bad_address.address = "0x6fac4d18c912343bf86fa7049364dd4e424ab9c0".into();
    assert_eq!(
        address::verify(&bad_address, &expect, &pool_trust),
        Err(Refusal::Attestation)
    );

    // The webhook vector: each of its four parts changed on its own.
    let v: serde_json::Value = serde_json::from_str(WEBHOOK_VECTOR).unwrap();
    let secret = v["secret"].as_str().unwrap();
    let ts = v["timestamp"].as_i64().unwrap();
    let body = v["raw_body"].as_str().unwrap();
    let header = v["header"].as_str().unwrap();
    assert!(webhook::verify(header, body.as_bytes(), secret, ts).is_ok());
    let tampered_body = body.replace(
        "dep_01JAXF2Q8N3M6P9R1T4V7X0Z2B",
        "dep_01JAXF2Q8N3M6P9R1T4V7X0Z2C",
    );
    assert_ne!(tampered_body, body);
    assert_eq!(
        webhook::verify(header, tampered_body.as_bytes(), secret, ts),
        Err(webhook::WebhookError::Mismatch)
    );
    assert_eq!(
        webhook::verify(
            header,
            body.as_bytes(),
            "whsec_test_9f8e7d6c5b4a39281706f5e4d3c2b1a1",
            ts
        ),
        Err(webhook::WebhookError::Mismatch)
    );
    assert_eq!(
        webhook::verify(
            &header.replace("v1=a1", "v1=a2"),
            body.as_bytes(),
            secret,
            ts
        ),
        Err(webhook::WebhookError::Mismatch)
    );
    assert_eq!(
        webhook::verify(
            &header.replace("t=1760700000", "t=1760700001"),
            body.as_bytes(),
            secret,
            ts
        ),
        Err(webhook::WebhookError::Mismatch)
    );
}

// ---- the subscription of a Kenari Pay for GoPay merchant ----

#[test]
fn the_subscription_example_decodes_round_trips_and_says_every_field() {
    let sub: Subscription = round_trip("subscription.json", SUBSCRIPTION);
    assert!(sub.id.starts_with("sub_"));
    assert_eq!(sub.status, SubscriptionStatus::Active);
    assert_eq!(sub.status.as_str(), "active");
    assert_eq!(sub.price_idr, 199_000);
    assert!(sub.entitled && sub.livemode);
    let end = sub.current_period_end.unwrap();
    assert!(sub.current_period_start.unwrap() < end);
    // A period is 30 days, and the grace 7.
    assert_eq!(end - sub.current_period_start.unwrap(), 30 * 86_400);
    assert_eq!(sub.grace_ends_at, Some(end + 7 * 86_400));
    // Each connected account's own plan.
    assert_eq!(sub.accounts.len(), 1);
    let account = &sub.accounts[0];
    assert!(account.account_id.starts_with("qra_"));
    assert_eq!(account.provider, QrisProvider::Gopay);
    assert_eq!(account.status, SubscriptionAccountStatus::Active);
    assert_eq!(account.status.as_str(), "active");
    assert_eq!(account.period_end, Some(end));
    assert!(account.entitled && !account.ending);
    // A gateway older than `accounts` answers none, and the subscription still decodes.
    let mut v: serde_json::Value = serde_json::from_str(SUBSCRIPTION).unwrap();
    v.as_object_mut().unwrap().remove("accounts");
    let older: Subscription = serde_json::from_value(v).unwrap();
    assert!(older.accounts.is_empty());
    // An account status this SDK does not know still decodes.
    let mut v: serde_json::Value = serde_json::from_str(SUBSCRIPTION).unwrap();
    v["accounts"][0]["status"] = "paused".into();
    let later: Subscription = serde_json::from_value(v).unwrap();
    assert_eq!(later.accounts[0].status, SubscriptionAccountStatus::Unknown);
    // A status this SDK does not know still decodes, and entitlement is what decides.
    let mut v: serde_json::Value = serde_json::from_str(SUBSCRIPTION).unwrap();
    v["status"] = "on_hold".into();
    let later: Subscription = serde_json::from_value(v).unwrap();
    assert_eq!(later.status, SubscriptionStatus::Unknown);
    // `livemode` and `entitled` are required.
    for field in ["livemode", "entitled"] {
        let mut v: serde_json::Value = serde_json::from_str(SUBSCRIPTION).unwrap();
        v.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<Subscription>(v).is_err(),
            "{field}"
        );
    }
}

#[test]
fn the_subscription_inactive_example_is_a_402_the_sdk_names() {
    let body: ErrorBody = round_trip("error_subscription_inactive.json", ERROR_SUBSCRIPTION);
    assert_eq!(body.error.code, "subscription_inactive");
    let error = Api::decode::<QrisInvoice>(402, ERROR_SUBSCRIPTION.as_bytes()).unwrap_err();
    assert_eq!(
        error,
        ApiError::Status {
            code: 402,
            error_code: Some("subscription_inactive".into())
        }
    );
    assert!(error.is_subscription_inactive());
    assert_eq!(
        kenari_pay_sdk::api::SUBSCRIPTION_INACTIVE,
        body.error.code.as_str()
    );
    // The same code on another status, or another code on a 402, is not it.
    assert!(
        !Api::decode::<QrisInvoice>(403, ERROR_SUBSCRIPTION.as_bytes())
            .unwrap_err()
            .is_subscription_inactive()
    );
    assert!(!Api::decode::<QrisInvoice>(402, ERROR_QRIS.as_bytes())
        .unwrap_err()
        .is_subscription_inactive());
}

#[test]
fn the_qris_account_missing_example_is_a_409_the_sdk_names() {
    let body: ErrorBody = round_trip("error_qris_account_missing.json", ERROR_QRIS_ACCOUNT);
    assert_eq!(
        kenari_pay_sdk::api::QRIS_ACCOUNT_MISSING,
        body.error.code.as_str()
    );
    let error = Api::decode::<QrisInvoice>(409, ERROR_QRIS_ACCOUNT.as_bytes()).unwrap_err();
    assert!(error.is_qris_account_missing());
    assert!(!error.is_subscription_inactive());
    // The same code on another status is not it.
    assert!(
        !Api::decode::<QrisInvoice>(402, ERROR_QRIS_ACCOUNT.as_bytes())
            .unwrap_err()
            .is_qris_account_missing()
    );
}

#[test]
fn the_subscription_webhook_vector_verifies_and_reads_as_a_past_due_event() {
    let v: serde_json::Value = serde_json::from_str(WEBHOOK_SUBSCRIPTION).unwrap();
    let (secret, ts) = (
        v["secret"].as_str().unwrap(),
        v["timestamp"].as_i64().unwrap(),
    );
    let (body, header) = (
        v["raw_body"].as_str().unwrap(),
        v["header"].as_str().unwrap(),
    );
    let event = webhook::verify(header, body.as_bytes(), secret, ts).unwrap();
    assert_eq!(event.event_type, EventType::SubscriptionPastDue);
    assert!(event.event_type.is_subscription());
    assert_eq!(event.event_type.as_str(), "subscription.past_due");
    let sub = event.subscription.as_ref().unwrap();
    assert!(sub.subscription_id.starts_with("sub_"));
    assert_eq!(sub.seq, 5);
    assert!(
        event.deposit.is_none() && event.qris_invoice.is_none() && event.alipay_invoice.is_none()
    );
    // It serializes back to the exact signed bytes.
    assert_eq!(serde_json::to_string(&event).unwrap(), body);
    assert_eq!(webhook::sign(secret, ts, body.as_bytes()), header);
    // A tampered body is refused.
    let tampered = body.replace("\"seq\":5", "\"seq\":6");
    assert_ne!(tampered, body);
    assert!(webhook::verify(header, tampered.as_bytes(), secret, ts).is_err());
    // Every subscription type reads its ids, and one without them is not an event.
    for t in [
        "subscription.renewal_due",
        "subscription.past_due",
        "subscription.lapsed",
        "subscription.active",
    ] {
        let raw = body.replace("subscription.past_due", t);
        let e: WebhookEvent = serde_json::from_str(&raw).unwrap();
        assert_eq!(e.event_type.as_str(), t);
        assert!(e.subscription.is_some(), "{t}");
        let bare = serde_json::json!({"id": "evt_1", "type": t, "created_at": 1, "data": {}});
        assert!(serde_json::from_value::<WebhookEvent>(bare).is_err(), "{t}");
    }
}
