//! The merchant API's types, as the gateway sends and reads them (`docs/api.md`).
//!
//! The rules every type here follows:
//!
//! - Every field the API says may be null is an [`Option`], and a field that is missing decodes
//!   the same as a null one.
//! - A field the SDK does not know is ignored, because a newer gateway may add fields.
//! - An unknown `kind`, `status`, `family` or webhook `type` decodes to the `Unknown` variant of
//!   its enum instead of failing, so a merchant on an older SDK never stops decoding the feed. The
//!   variant keeps nothing of the text, so match it as "something I do not understand yet" and
//!   hold the item for a person rather than guessing.
//! - `livemode` and `simulated` are required, with no default. An answer that does not say which
//!   network it comes from cannot be told apart from a sandbox one, so it fails to decode.
//! - Token amounts stay decimal strings, because a token amount can exceed 2^53.
//!   [`Deposit::amount_units`] parses one. QRIS amounts are whole rupiah as JSON integers, which
//!   never come near 2^53. Alipay points are whole numbers as JSON integers too, and an Alipay
//!   pack's `price` is a decimal string in its `currency`, shown as it is.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Address family. It decides the address format and the watcher code of the gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    /// `0x` and 40 hex characters, one address for every EVM chain.
    Evm,
    /// A base58 public key.
    Solana,
    /// A family this SDK does not know.
    #[serde(other)]
    Unknown,
}

impl Family {
    /// The name on the wire. `unknown` for [`Family::Unknown`], which no gateway accepts.
    pub fn as_str(self) -> &'static str {
        match self {
            Family::Evm => "evm",
            Family::Solana => "solana",
            Family::Unknown => "unknown",
        }
    }
}

/// Which model an address belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressKind {
    /// Derived offline by the merchant and attested by the merchant's key.
    Pool,
    /// Computed by the gateway from a factory, the merchant's payout wallet and a salt.
    Forwarder,
    /// A kind this SDK does not know.
    #[serde(other)]
    Unknown,
}

impl AddressKind {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            AddressKind::Pool => "pool",
            AddressKind::Forwarder => "forwarder",
            AddressKind::Unknown => "unknown",
        }
    }
}

/// Where a deposit is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepositStatus {
    /// Seen at the chain head, not final. Do not credit.
    Detected,
    /// Final enough to credit.
    Confirmed,
    /// Dropped before confirmation. It can return to `detected`.
    Orphaned,
    /// Was confirmed, then vanished before the chain finalized. Never expected. Alert a person
    /// and never debit automatically.
    Reverted,
    /// A status this SDK does not know. Never credit it.
    #[serde(other)]
    Unknown,
}

impl DepositStatus {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            DepositStatus::Detected => "detected",
            DepositStatus::Confirmed => "confirmed",
            DepositStatus::Orphaned => "orphaned",
            DepositStatus::Reverted => "reverted",
            DepositStatus::Unknown => "unknown",
        }
    }
}

/// The `type` of a webhook event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventType {
    /// `deposit.detected`
    #[serde(rename = "deposit.detected")]
    DepositDetected,
    /// `deposit.confirmed`
    #[serde(rename = "deposit.confirmed")]
    DepositConfirmed,
    /// `deposit.orphaned`
    #[serde(rename = "deposit.orphaned")]
    DepositOrphaned,
    /// `deposit.reverted`
    #[serde(rename = "deposit.reverted")]
    DepositReverted,
    /// `qris_invoice.paid`
    #[serde(rename = "qris_invoice.paid")]
    QrisInvoicePaid,
    /// `qris_invoice.expired`
    #[serde(rename = "qris_invoice.expired")]
    QrisInvoiceExpired,
    /// `qris_invoice.repeat_paid`: the invoice's [`QrisInvoice::repeat_payments`] changed (a new
    /// repeat payment, or one read reversed later).
    #[serde(rename = "qris_invoice.repeat_paid")]
    QrisInvoiceRepeatPaid,
    /// `alipay_invoice.paid`: the first drain of the customer's balance into the invoice.
    #[serde(rename = "alipay_invoice.paid")]
    AlipayInvoicePaid,
    /// `alipay_invoice.drained`: a later drain into an invoice that is already `paid`.
    #[serde(rename = "alipay_invoice.drained")]
    AlipayInvoiceDrained,
    /// `alipay_invoice.expired`: the link expired, or the merchant cancelled the invoice, with
    /// nothing drained.
    #[serde(rename = "alipay_invoice.expired")]
    AlipayInvoiceExpired,
    /// `subscription.renewal_due`: the trial or the paid period of the merchant's Kenari Pay
    /// subscription ends in 7, 3 or 1 days.
    #[serde(rename = "subscription.renewal_due")]
    SubscriptionRenewalDue,
    /// `subscription.past_due`: the trial or the period ended unpaid. New invoices go on until the
    /// grace ends.
    #[serde(rename = "subscription.past_due")]
    SubscriptionPastDue,
    /// `subscription.lapsed`: new invoices are refused (`402 subscription_inactive`). Invoices
    /// already made are still matched.
    #[serde(rename = "subscription.lapsed")]
    SubscriptionLapsed,
    /// `subscription.active`: paid, new invoices are accepted again.
    #[serde(rename = "subscription.active")]
    SubscriptionActive,
    /// An event type this SDK does not know. Answer 2xx and ignore it.
    #[serde(other, rename = "unknown")]
    Unknown,
}

impl EventType {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            EventType::DepositDetected => "deposit.detected",
            EventType::DepositConfirmed => "deposit.confirmed",
            EventType::DepositOrphaned => "deposit.orphaned",
            EventType::DepositReverted => "deposit.reverted",
            EventType::QrisInvoicePaid => "qris_invoice.paid",
            EventType::QrisInvoiceExpired => "qris_invoice.expired",
            EventType::QrisInvoiceRepeatPaid => "qris_invoice.repeat_paid",
            EventType::AlipayInvoicePaid => "alipay_invoice.paid",
            EventType::AlipayInvoiceDrained => "alipay_invoice.drained",
            EventType::AlipayInvoiceExpired => "alipay_invoice.expired",
            EventType::SubscriptionRenewalDue => "subscription.renewal_due",
            EventType::SubscriptionPastDue => "subscription.past_due",
            EventType::SubscriptionLapsed => "subscription.lapsed",
            EventType::SubscriptionActive => "subscription.active",
            EventType::Unknown => "unknown",
        }
    }

    /// Whether the event is about a deposit, so its `data` is a [`DepositRef`].
    pub fn is_deposit(self) -> bool {
        matches!(
            self,
            EventType::DepositDetected
                | EventType::DepositConfirmed
                | EventType::DepositOrphaned
                | EventType::DepositReverted
        )
    }

    /// Whether the event is about a QRIS invoice, so its `data` is a [`QrisInvoiceRef`].
    pub fn is_qris_invoice(self) -> bool {
        matches!(
            self,
            EventType::QrisInvoicePaid
                | EventType::QrisInvoiceExpired
                | EventType::QrisInvoiceRepeatPaid
        )
    }

    /// Whether the event is about an Alipay invoice, so its `data` is an [`AlipayInvoiceRef`].
    pub fn is_alipay_invoice(self) -> bool {
        matches!(
            self,
            EventType::AlipayInvoicePaid
                | EventType::AlipayInvoiceDrained
                | EventType::AlipayInvoiceExpired
        )
    }

    /// Whether the event is about the merchant's Kenari Pay subscription, so its `data` is a
    /// [`SubscriptionRef`].
    pub fn is_subscription(self) -> bool {
        matches!(
            self,
            EventType::SubscriptionRenewalDue
                | EventType::SubscriptionPastDue
                | EventType::SubscriptionLapsed
                | EventType::SubscriptionActive
        )
    }
}

/// Where a QRIS invoice is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrisInvoiceStatus {
    /// Waiting for the payment. Do not credit.
    Open,
    /// A payment was matched to it. See [`QrisInvoice::paid_exactly`] before crediting.
    Paid,
    /// Its time to pay ran out without a match. A late payment can still move it to `paid` until
    /// `match_until`, so keep it pending until then.
    Expired,
    /// A status this SDK does not know. Never credit it.
    #[serde(other)]
    Unknown,
}

impl QrisInvoiceStatus {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            QrisInvoiceStatus::Open => "open",
            QrisInvoiceStatus::Paid => "paid",
            QrisInvoiceStatus::Expired => "expired",
            QrisInvoiceStatus::Unknown => "unknown",
        }
    }
}

/// The kind of QRIS account an invoice collects with. The merchant never talks to it: the gateway
/// holds the account and watches its feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrisProvider {
    /// A GoPay merchant account (GoBiz).
    Gopay,
    /// A ShopeePay merchant account.
    Shopee,
    /// A Merchant BCA account.
    Bca,
    /// A simulated account: the sandbox's, or the test account of the live gateway's QRIS test mode,
    /// whose invoices answer `livemode: false`. Never on a live invoice.
    Simulated,
    /// A provider this SDK does not know. The invoice is still read, and its status still decides.
    /// Never send it in a request, no gateway accepts it.
    #[serde(other)]
    Unknown,
}

impl QrisProvider {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            QrisProvider::Gopay => "gopay",
            QrisProvider::Shopee => "shopee",
            QrisProvider::Bca => "bca",
            QrisProvider::Simulated => "simulated",
            QrisProvider::Unknown => "unknown",
        }
    }
}

/// How a paid QRIS invoice was matched to its payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchedBy {
    /// The gateway's watcher found exactly one payment of the amount due in the invoice's window.
    Feed,
    /// An operator assigned a payment by hand. `paid_amount` can differ from `amount_due`.
    Operator,
    /// The merchant linked a held payment to the invoice by hand, in its portal. `paid_amount` can
    /// differ from `amount_due`, as for `Operator`.
    Merchant,
    /// `POST /v1/sandbox/qris/invoices/{id}/pay` on the sandbox, or `POST
    /// /v1/test/qris/invoices/{id}/pay` (and Pay in the portal) on a test invoice of the live
    /// gateway. Never on a live invoice.
    Simulated,
    /// A way this SDK does not know. Hold the invoice for a person.
    #[serde(other)]
    Unknown,
}

impl MatchedBy {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            MatchedBy::Feed => "feed",
            MatchedBy::Operator => "operator",
            MatchedBy::Merchant => "merchant",
            MatchedBy::Simulated => "simulated",
            MatchedBy::Unknown => "unknown",
        }
    }
}

/// Whether a key epoch still hands out addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyStatus {
    /// New addresses come from it.
    Active,
    /// No new addresses, the old ones are still watched.
    Retired,
    /// A status this SDK does not know.
    #[serde(other)]
    Unknown,
}

/// A token the gateway can receive on a chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    /// `<chain>:<symbol lowercase>`, for example `base:usdc`.
    pub asset: String,
    /// The token's symbol.
    pub symbol: String,
    /// The token contract on the chain (the mint on Solana).
    pub contract: String,
    /// Decimals of the token.
    pub decimals: u8,
    /// The smallest deposit reported as creditable, a decimal string in the smallest unit.
    pub min_units: String,
}

/// One enabled network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Network {
    /// The chain id, for example `base`.
    pub chain: String,
    /// The chain's family.
    pub family: Family,
    /// A name for people.
    pub name: String,
    /// The assets enabled on the chain.
    pub assets: Vec<Asset>,
    /// About how long a deposit takes to confirm, in seconds.
    pub confirm_hint_secs: u32,
    /// The explorer link with `{tx}` where the transaction hash goes.
    pub explorer_tx_url: String,
}

/// The answer of `GET /v1/networks`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Networks {
    /// `true` on the live gateway, `false` on the sandbox.
    pub livemode: bool,
    /// The enabled networks.
    pub networks: Vec<Network>,
}

/// What a merchant needs to recompute a forwarder address.
///
/// Every address is lower case and the salt is `0x` and 64 hex characters. None of it is to be
/// trusted before [`crate::address::verify`] has compared it with what the merchant pinned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForwarderBlock {
    /// The factory that deploys the forwarder.
    pub factory: String,
    /// The implementation the factory clones.
    pub implementation: String,
    /// The wallet the forwarder pays out to.
    pub payout: String,
    /// The fee sealed into the address, in basis points.
    pub fee_bps: u16,
    /// The CREATE2 salt.
    pub salt: String,
}

/// A customer's deposit address (`POST /v1/addresses` and `POST /v1/addresses/{id}/reissue`).
///
/// Run it through [`crate::address::verify`] before you show it or store it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    /// `adr_...`
    pub id: String,
    /// The merchant's id for the customer, echoed.
    pub customer_ref: String,
    /// The address family.
    pub family: Family,
    /// The address, in canonical form.
    pub address: String,
    /// `pool` or `forwarder`. An answer that says nothing is a pool address.
    pub kind: Option<AddressKind>,
    /// For a forwarder, the block the address is recomputed from. Null for a pool address.
    pub forwarder: Option<ForwarderBlock>,
    /// The key epoch of a pool address. Null for a forwarder.
    pub key_epoch: Option<u32>,
    /// The index within the epoch's pool. Null for a forwarder.
    pub pool_index: Option<u32>,
    /// The hex ed25519 attestation of a pool address. Null for a forwarder.
    pub attestation: Option<String>,
    /// The enabled networks of the family. This is the gateway's claim and decides nothing.
    pub networks: Vec<Network>,
    /// `true` on the live gateway, `false` on the sandbox.
    pub livemode: bool,
    /// When the address was first allocated, in unix seconds.
    pub created_at: i64,
}

/// A deposit, as the pull feed and `GET /v1/deposits/{id_or_key}` show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deposit {
    /// `dep_...`
    pub id: String,
    /// `{chain}:{tx_hash}:{event_index}`, the natural idempotency key.
    pub key: String,
    /// The feed position, reassigned on every state change.
    pub seq: i64,
    /// The merchant's id for the customer that owns the address.
    pub customer_ref: String,
    /// `adr_...` of the receiving address.
    pub address_id: String,
    /// The family of the receiving address.
    pub family: Family,
    /// The receiving address.
    pub address: String,
    /// The chain id.
    pub chain: String,
    /// The asset id.
    pub asset: String,
    /// The token's symbol.
    pub symbol: String,
    /// The token contract.
    pub contract: String,
    /// Decimals of the token.
    pub decimals: u8,
    /// The amount, a decimal string in the smallest unit. See [`Deposit::amount_units`].
    pub amount_units: String,
    /// The transaction hash or signature.
    pub tx_hash: String,
    /// EVM: the log index as a decimal string. Solana: the receiving token account.
    pub event_index: String,
    /// The sender when known.
    pub from: Option<String>,
    /// The block number or slot.
    pub block_number: i64,
    /// The block hash, null while unknown.
    pub block_hash: Option<String>,
    /// Where the deposit is in its life.
    pub status: DepositStatus,
    /// `true` when `amount_units` is below the asset's `min_units`. Do not credit it.
    pub below_minimum: bool,
    /// When it was first seen, in unix seconds.
    pub detected_at: i64,
    /// When it was confirmed, null until then.
    pub confirmed_at: Option<i64>,
    /// The explorer link, null for a simulated deposit.
    pub explorer_url: Option<String>,
    /// `true` on the live gateway, `false` on the sandbox.
    pub livemode: bool,
    /// `true` only for a sandbox deposit made without a chain.
    pub simulated: bool,
}

impl Deposit {
    /// `amount_units` as an integer. `None` for anything that is not plain decimal digits that fit
    /// in a `u128`, so the caller holds the deposit instead of guessing. A sign, a space or an
    /// empty text is not a number here.
    pub fn amount_units(&self) -> Option<u128> {
        parse_units(&self.amount_units)
    }
}

/// The answer of `GET /v1/deposits`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositsPage {
    /// The deposits with `seq` above the cursor, ascending.
    pub deposits: Vec<Deposit>,
    /// The last `seq` of the page, or the cursor when the page is empty.
    pub next_seq: i64,
    /// Whether more follow.
    pub has_more: bool,
}

/// The answer of `GET /v1/customers/{customer_ref}/deposits`, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomerDeposits {
    /// The customer's newest deposits, below minimum ones included.
    pub deposits: Vec<Deposit>,
}

/// One thing a sweep moved into the merchant's payout wallet: a token, or the native currency, of
/// one forwarder address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SweepItem {
    /// `swi_...`
    pub id: String,
    /// The feed position.
    pub seq: i64,
    /// `swp_...`, the transaction this item was in. Several items share one.
    pub sweep_id: String,
    /// The chain id.
    pub chain: String,
    /// The asset id, null for the chain's native currency.
    pub asset: Option<String>,
    /// The symbol.
    pub symbol: String,
    /// The token contract, null for the native currency.
    pub contract: Option<String>,
    /// Decimals, 18 for the native currency.
    pub decimals: u8,
    /// `adr_...` of the flushed address.
    pub address_id: String,
    /// The merchant's id for the customer.
    pub customer_ref: String,
    /// The flushed deposit address.
    pub address: String,
    /// The payout wallet the address is sealed to.
    pub payout: String,
    /// What reached the payout wallet, a decimal string. Null for a value that did not fit 64 bits.
    pub amount_units: Option<String>,
    /// What reached the fee recipient, a decimal string. Null for a value that did not fit 64 bits.
    pub fee_units: Option<String>,
    /// The transaction hash.
    pub tx_hash: String,
    /// The block number.
    pub block_number: i64,
    /// When the sweep was confirmed, in unix seconds.
    pub confirmed_at: i64,
    /// The explorer link.
    pub explorer_url: String,
    /// `true` on the live gateway, `false` on the sandbox.
    pub livemode: bool,
}

impl SweepItem {
    /// `amount_units` as an integer, `None` when it is null or not plain decimal digits.
    pub fn amount_units(&self) -> Option<u128> {
        self.amount_units.as_deref().and_then(parse_units)
    }

    /// `fee_units` as an integer, `None` when it is null or not plain decimal digits.
    pub fn fee_units(&self) -> Option<u128> {
        self.fee_units.as_deref().and_then(parse_units)
    }
}

/// The answer of `GET /v1/sweeps`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SweepsPage {
    /// The items with `seq` above the cursor, ascending.
    pub sweeps: Vec<SweepItem>,
    /// The last `seq` of the page, or the cursor when the page is empty.
    pub next_seq: i64,
    /// Whether more follow.
    pub has_more: bool,
}

/// Whether a QRIS invoice's unique code is added to its base amount or taken off it. The invoice's
/// `amount_due` is `base_amount + unique_code` (`Add`) or `base_amount - unique_code` (`Subtract`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UniqueCodeMode {
    /// The code rides on top of the base amount: the customer pays up to Rp999 more. The gateway's
    /// default.
    #[default]
    Add,
    /// The code is taken off the base amount, so the customer never pays more than the base amount.
    /// Take the code from your own fee, and ask a `max_unique_code` no larger than that fee.
    Subtract,
}

impl UniqueCodeMode {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            UniqueCodeMode::Add => "add",
            UniqueCodeMode::Subtract => "subtract",
        }
    }
}

/// How the gateway chooses a QRIS invoice's unique code among the free codes from
/// `min_unique_code` to `max_unique_code`. Past that range it takes the smallest free code either
/// way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UniqueCodePick {
    /// The smallest free code. The gateway's default.
    #[default]
    Smallest,
    /// A free code at random, each with the same chance, so the codes spread over the range
    /// instead of starting at its floor.
    Random,
}

impl UniqueCodePick {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            UniqueCodePick::Smallest => "smallest",
            UniqueCodePick::Random => "random",
        }
    }
}

/// The body of `POST /v1/qris/invoices`: ask for a QRIS invoice.
///
/// The same `reference` again returns the invoice made the first time, whatever the rest of the
/// body says, so a retry after a timeout never makes a second invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateQrisInvoice {
    /// The merchant's own id for this payment, 1 to 128 characters, unique per merchant.
    pub reference: String,
    /// The merchant's id for the customer.
    pub customer_ref: String,
    /// The base amount in whole rupiah, 1000 to 9999000. The customer pays this plus a unique
    /// code of Rp0 to Rp999 (or minus it, see `unique_code_mode`), the invoice's `amount_due`.
    pub amount_idr: i64,
    /// The largest unique code wanted, 0 to 999. The gateway picks the smallest free code up to
    /// it, and above it up to 999 only when every code up to it is taken. `None` leaves it out of
    /// the body, which the gateway reads as 999.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_unique_code: Option<u16>,
    /// The smallest unique code wanted, 0 to 999 and not above `max_unique_code` (the gateway
    /// answers 400 otherwise). The gateway's search for the smallest free code starts here instead
    /// of at 1, and no code under it is ever taken, the fallbacks included. `None` leaves it out of
    /// the body, which the gateway reads as 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_unique_code: Option<u16>,
    /// Add the code to `amount_idr` or take it off. With `Subtract` the code is the smallest free
    /// one up to `max_unique_code` taken off the amount, and when every one is held the gateway
    /// falls back to adding a code of 1 to 999 (the invoice then says `Add`). `None` leaves it out
    /// of the body, which the gateway reads as `Add`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_code_mode: Option<UniqueCodeMode>,
    /// The smallest free code of `min_unique_code` to `max_unique_code`, or with `Random` one of
    /// them at random. `None` leaves it out of the body, which the gateway reads as `Smallest`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_code_pick: Option<UniqueCodePick>,
    /// How long the invoice is open, in seconds, 300 to 3600: `expires_at` is `created_at` plus
    /// this, and the late grace runs from `expires_at` as always. `None` leaves it out of the body,
    /// which the gateway reads as its default, 15 minutes. A payment late in a long invoice is seen
    /// within a minute or two rather than seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in: Option<u32>,
    /// The kind of QRIS account to collect with. `None` leaves it out of the body, and the gateway
    /// picks the merchant's usable account of the lowest priority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<QrisProvider>,
    /// Send the invoice's QRIS to a buyer's Telegram chat through the merchant's own store bot,
    /// connected once in the portal (Settings, Bot toko Anda). `None` leaves it out of the body,
    /// and nothing is sent. The invoice answers [`QrisInvoice::telegram`] with what became of the
    /// send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram: Option<QrisTelegramSend>,
}

impl CreateQrisInvoice {
    /// The request for `amount_idr` with no `max_unique_code`, no `min_unique_code`, no
    /// `unique_code_mode`, no `unique_code_pick`, no `expires_in`, no `provider` and no `telegram`,
    /// so the gateway's defaults apply.
    pub fn new(reference: &str, customer_ref: &str, amount_idr: i64) -> CreateQrisInvoice {
        CreateQrisInvoice {
            reference: reference.to_string(),
            customer_ref: customer_ref.to_string(),
            amount_idr,
            max_unique_code: None,
            min_unique_code: None,
            unique_code_mode: None,
            unique_code_pick: None,
            expires_in: None,
            provider: None,
            telegram: None,
        }
    }
}

/// Where [`CreateQrisInvoice::telegram`] sends the QRIS: the buyer's chat with the merchant's own
/// Telegram store bot. Kenari Pay sends the QR as a picture with the amount to pay and when it
/// expires, edits its caption to `Lunas` (`Paid` in English) when the invoice is paid and says when
/// it expired unpaid.
/// Payment messages only: the merchant's own program still delivers the goods once the invoice is
/// `paid`, and Kenari Pay never reads the bot's messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisTelegramSend {
    /// The buyer's chat with the store bot, as Telegram gave it to the bot. A group's is negative.
    pub chat_id: i64,
    /// A line under the amount (`Catatan: ...`, `Note: ...` in English), 1 to 100 characters with
    /// no control character.
    /// `None` leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The language of the captions. `None` leaves it out of the body, which the gateway reads as
    /// [`TelegramLang::Id`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<TelegramLang>,
}

impl QrisTelegramSend {
    /// A send to `chat_id` with no note, in Indonesian.
    pub fn new(chat_id: i64) -> QrisTelegramSend {
        QrisTelegramSend {
            chat_id,
            note: None,
            lang: None,
        }
    }
}

/// The language of a Telegram QRIS caption.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TelegramLang {
    /// Indonesian, the gateway's default.
    Id,
    /// English.
    En,
}

impl TelegramLang {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            TelegramLang::Id => "id",
            TelegramLang::En => "en",
        }
    }
}

/// What became of the QRIS sent to a buyer's Telegram chat, [`QrisInvoice::telegram`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisInvoiceTelegram {
    /// The buyer's chat the QRIS was sent to.
    pub chat_id: i64,
    /// Whether the chat has it.
    pub status: QrisTelegramStatus,
}

/// Where a Telegram QRIS send stands. It never decides the invoice: a `Failed` send leaves the
/// invoice payable as any other, so show the QRIS another way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrisTelegramStatus {
    /// Not sent yet.
    Pending,
    /// The buyer's chat has the QRIS.
    Sent,
    /// It could not be sent: the buyer blocked the bot or never started it, or the bot was
    /// disconnected or its token refused before the send.
    Failed,
    /// A state this SDK does not know.
    #[serde(other)]
    Unknown,
}

impl QrisTelegramStatus {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            QrisTelegramStatus::Pending => "pending",
            QrisTelegramStatus::Sent => "sent",
            QrisTelegramStatus::Failed => "failed",
            QrisTelegramStatus::Unknown => "unknown",
        }
    }
}

/// A QRIS invoice, as `POST /v1/qris/invoices`, `GET /v1/qris/invoices/{id_or_reference}` and the
/// QRIS feed show it.
///
/// Amounts are whole rupiah, as JSON integers (no smallest unit strings as for tokens).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisInvoice {
    /// `qri_...`
    pub id: String,
    /// The merchant's own id for the payment, echoed.
    pub reference: String,
    /// The merchant's id for the customer, echoed.
    pub customer_ref: String,
    /// The kind of QRIS account the invoice collects with.
    pub provider: QrisProvider,
    /// Where the invoice is in its life.
    pub status: QrisInvoiceStatus,
    /// The base amount the merchant asked for, in rupiah.
    pub base_amount: i64,
    /// The unique code added to the base amount or taken off it (`unique_code_mode`), Rp0 to Rp999.
    pub unique_code: u16,
    /// The mode the invoice used: a `Subtract` request that fell back to adding says `Add`. An
    /// answer without it (a gateway before 0.3.0 of this SDK) reads as `Add`.
    #[serde(default)]
    pub unique_code_mode: UniqueCodeMode,
    /// What the customer pays, `base_amount + unique_code` (`Add`) or `base_amount - unique_code`
    /// (`Subtract`), in rupiah. Show it with the code as its own line.
    pub amount_due: i64,
    /// The dynamic QRIS payload to render as a QR code. It carries `amount_due`.
    pub qris: String,
    /// When the invoice was made, in unix seconds.
    pub created_at: i64,
    /// When the time to pay ends and the invoice turns `expired`, in unix seconds.
    pub expires_at: i64,
    /// Until when a late payment of `amount_due` is still matched to this invoice, in unix seconds.
    pub match_until: i64,
    /// Until when a payment check ([`crate::api::Api::check_qris_invoice`]) watches the invoice, in
    /// unix seconds. Until then a payment of exactly `amount_due` that lands after `match_until`
    /// still pays it, when no other invoice of the amount could take it. On a paid invoice it is
    /// how long its amount stays held after a late payment. `None` when the invoice was never
    /// watched, and when an older gateway leaves it out.
    #[serde(default)]
    pub watch_until: Option<i64>,
    /// When it was paid, null until then.
    pub paid_at: Option<i64>,
    /// What was paid, in rupiah, null until then.
    pub paid_amount: Option<i64>,
    /// The payer's QRIS issuer when the feed names it, such as `DANA`.
    pub payer_issuer: Option<String>,
    /// How the payment was matched, null until paid.
    pub matched_by: Option<MatchedBy>,
    /// The settled payments of exactly `amount_due` that landed in the invoice's window besides
    /// the payment that paid it, oldest first: the payer paid the same QR again. An entry's
    /// `paid_at` can be earlier than the invoice's `paid_at` when the feed showed it later. The
    /// money is the merchant's to credit to the same customer or to refund, once per
    /// [`QrisRepeatPayment::feed_tx_id`]. Empty when an older gateway leaves it out.
    #[serde(default)]
    pub repeat_payments: Vec<QrisRepeatPayment>,
    /// The feed position, reassigned on every state change and every repeat payment.
    pub seq: i64,
    /// `true` on the live gateway, `false` on the sandbox and for a test invoice of the live
    /// gateway's QRIS test mode (made with the merchant's test key, `kp_test_...`).
    pub livemode: bool,
    /// What became of the QRIS sent to the buyer's Telegram chat, only on an invoice made with
    /// [`CreateQrisInvoice::telegram`]. `None` on every other invoice and from an older gateway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram: Option<QrisInvoiceTelegram>,
}

/// A second payment of a QRIS invoice, besides the one that paid it, an entry of
/// [`QrisInvoice::repeat_payments`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisRepeatPayment {
    /// The feed's transaction id, unique per payment. Key a credit on it.
    pub feed_tx_id: String,
    /// What was paid, in rupiah, equal to the invoice's `amount_due`.
    pub amount: i64,
    /// The payer's QRIS issuer when the feed names it.
    pub issuer: Option<String>,
    /// When the payer paid (the feed's time), in unix seconds.
    pub paid_at: i64,
    /// When a later read showed this payment refunded, reversed, cancelled or denied, null until
    /// then. Do not credit a reversed repeat, and hold one already credited for a person.
    pub reversed_at: Option<i64>,
}

impl QrisRepeatPayment {
    /// `true` when the payment is exactly `invoice`'s `amount_due` and was not reversed. Only such a
    /// repeat is safe to credit without a person.
    pub fn creditable_for(&self, invoice: &QrisInvoice) -> bool {
        self.reversed_at.is_none() && self.amount == invoice.amount_due && self.amount > 0
    }
}

impl QrisInvoice {
    /// `true` when the invoice is `paid` and `paid_amount` is exactly `amount_due`. Only such an
    /// invoice is safe to credit without a person. A paid invoice with another amount was
    /// assigned by hand, by an operator or by the merchant in its portal: hold it for a person.
    pub fn paid_exactly(&self) -> bool {
        self.status == QrisInvoiceStatus::Paid && self.paid_amount == Some(self.amount_due)
    }
}

/// The answer of `GET /v1/qris/invoices`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisInvoicesPage {
    /// The invoices with `seq` above the cursor, ascending.
    pub invoices: Vec<QrisInvoice>,
    /// The last `seq` of the page, or the cursor when the page is empty.
    pub next_seq: i64,
    /// Whether more follow.
    pub has_more: bool,
}

/// What a payment check found, [`QrisCheck::verdict`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrisCheckVerdict {
    /// The invoice is paid. [`QrisCheck::payment`] is the feed row that paid it, null when the
    /// payment was assigned by hand (`matched_by` `operator` or `merchant`). Credit by the invoice
    /// and its `qris_invoice.paid` webhook as always, after [`QrisInvoice::paid_exactly`].
    Paid,
    /// A settlement or a refund of this amount the gateway could not give the invoice by itself, or
    /// an invoice whose window the operator closed. The operator decides, so tell the customer it is
    /// being looked at.
    NeedsOperator,
    /// The gateway could not read the account's feed: the account is not active, its session is
    /// gone, its feed is failing, or the check's read failed.
    CannotRead,
    /// No payment of this amount in what was read. The bank or wallet may still show it as being
    /// processed, and a watched invoice is still paid by a payment that lands later.
    NotFound,
    /// A verdict this SDK does not know. Never credit on it, hold the invoice for a person.
    #[serde(other)]
    Unknown,
}

impl QrisCheckVerdict {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            QrisCheckVerdict::Paid => "paid",
            QrisCheckVerdict::NeedsOperator => "needs_operator",
            QrisCheckVerdict::CannotRead => "cannot_read",
            QrisCheckVerdict::NotFound => "not_found",
            QrisCheckVerdict::Unknown => "unknown",
        }
    }
}

/// What a payment check did with the invoice's watch, [`QrisCheck::watch`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrisWatch {
    /// The invoice is watched now, until [`QrisInvoice::watch_until`]. A payment that lands by
    /// then pays it by itself, and the merchant hears `qris_invoice.paid`.
    Started,
    /// It was watched already, and the watch now runs until [`QrisInvoice::watch_until`].
    Extended,
    /// Too many invoices of the account are watched now, so this one is not.
    Full,
    /// The invoice is older than the gateway watches (made more than three days ago).
    TooOld,
    /// The invoice is paid.
    NotNeeded,
    /// A watch outcome this SDK does not know. Read [`QrisInvoice::watch_until`] for the watch.
    #[serde(other)]
    Unknown,
}

impl QrisWatch {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            QrisWatch::Started => "started",
            QrisWatch::Extended => "extended",
            QrisWatch::Full => "full",
            QrisWatch::TooOld => "too_old",
            QrisWatch::NotNeeded => "not_needed",
            QrisWatch::Unknown => "unknown",
        }
    }
}

/// The feed row that paid the invoice, [`QrisCheck::payment`]. It never holds a phone number, a
/// token or anything else of the merchant's session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisCheckPayment {
    /// The feed's transaction id, unique per payment.
    pub feed_tx_id: String,
    /// What was paid, in rupiah.
    pub amount: i64,
    /// The payer's QRIS issuer when the feed names it.
    pub issuer: Option<String>,
    /// The feed's status, `settlement` or `capture`. Kept as the feed's text, for a log or a
    /// person.
    pub status: String,
    /// When the payer paid (the feed's time), in unix seconds.
    pub transaction_time: i64,
}

/// Where the answer of a payment check comes from, [`QrisCheck::read`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisCheckRead {
    /// `true` when the answer comes from a read this check asked for, or one at most a minute old.
    pub fresh: bool,
    /// When that read ran, or the last read of the invoice when `fresh` is false, in unix seconds.
    /// Null when the feed was never read for the invoice.
    pub read_at: Option<i64>,
    /// How far the reads have reached for this invoice, in unix seconds: the feed is read from the
    /// start of its window up to here. Null when nothing was read yet.
    pub covered_until: Option<i64>,
    /// Whether the account's feed reads are failing now.
    pub feed_failing: bool,
}

/// The answer of `POST /v1/qris/invoices/{id_or_reference}/check`, a payment check of one invoice.
///
/// A check can pay the invoice, but it never chooses where money goes: it only applies the
/// gateway's matcher. Credit by [`QrisCheck::invoice`] and the `qris_invoice.paid` webhook as for
/// any invoice, never by the verdict alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisCheck {
    /// The invoice after the check, with [`QrisInvoice::watch_until`] set while it is watched.
    pub invoice: QrisInvoice,
    /// What the check found.
    pub verdict: QrisCheckVerdict,
    /// The feed row that paid the invoice, on a `paid` verdict. Null otherwise, and null when the
    /// payment was assigned by hand (`matched_by` `operator` or `merchant`).
    pub payment: Option<QrisCheckPayment>,
    /// What the check did with the invoice's watch.
    pub watch: QrisWatch,
    /// Where the answer comes from.
    pub read: QrisCheckRead,
}

/// A points pack on sale through Alipay, an entry of [`AlipayPacks::packs`] and the
/// [`AlipayInvoice::pack`] an invoice sells.
///
/// Packs and their prices are set in Alipay, so a merchant sells a pack and never an amount of its
/// own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlipayPack {
    /// The pack's id at Alipay, the `sku_id` of [`CreateAlipayInvoice`].
    pub sku_id: String,
    /// The pack's name as Alipay has it, such as `Saldo Rp100.000`.
    pub name: String,
    /// The price as Alipay gives it, a decimal string in `currency` such as `45.00`. Show it as it
    /// is.
    pub price: String,
    /// The price's currency, `CNY`.
    pub currency: String,
    /// The points the pack adds to the customer's balance at Alipay. What a point is worth is the
    /// merchant's rule (kenari: Rp1).
    pub points: i64,
}

/// The answer of `GET /v1/alipay/packs`: the packs on sale now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlipayPacks {
    /// `false` when the merchant has no Alipay account, the account is off, or Alipay says new
    /// purchases are not allowed. `packs` is then empty.
    pub available: bool,
    /// The packs on sale. Empty when an answer leaves it out.
    #[serde(default)]
    pub packs: Vec<AlipayPack>,
}

/// Where an Alipay invoice is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlipayInvoiceStatus {
    /// The Alipay link can be paid and nothing was drained yet. Do not credit.
    Open,
    /// The link ended at `expires_at` with nothing drained. A drain can still come until
    /// `match_until` and turn it `paid`, so keep the payment pending until then.
    Expired,
    /// The merchant cancelled it with nothing drained. Like `Expired`, a drain can still come
    /// until `match_until`, because the Alipay link is not withdrawn.
    Cancelled,
    /// At least one drain. Credit each entry of [`AlipayInvoice::drains`] once.
    Paid,
    /// A status this SDK does not know. Never credit on it alone, hold it for a person.
    #[serde(other)]
    Unknown,
}

impl AlipayInvoiceStatus {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            AlipayInvoiceStatus::Open => "open",
            AlipayInvoiceStatus::Expired => "expired",
            AlipayInvoiceStatus::Cancelled => "cancelled",
            AlipayInvoiceStatus::Paid => "paid",
            AlipayInvoiceStatus::Unknown => "unknown",
        }
    }
}

/// One drain of the customer's points balance at Alipay into an invoice, an entry of
/// [`AlipayInvoice::drains`]. A drain is final: the gateway lists one only after Alipay confirmed
/// the points were taken off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlipayDrain {
    /// `ald_...`, unique and stable. Credit each drain once, keyed on it.
    pub id: String,
    /// The points drained.
    pub points: i64,
    /// When the drain was confirmed, in unix seconds.
    pub drained_at: i64,
}

/// The body of `POST /v1/alipay/invoices`: ask for an Alipay invoice for one pack.
///
/// The same `reference` again returns the invoice made the first time, whatever the rest of the
/// body says, so a retry after a timeout never makes a second invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateAlipayInvoice {
    /// The merchant's own id for this payment, 1 to 128 characters, unique per merchant.
    pub reference: String,
    /// The merchant's fixed id for the customer, 1 to 128 characters with no leading or trailing
    /// space. Alipay keeps the customer's points under it, so it must never change for a customer.
    pub customer_ref: String,
    /// One of the packs `GET /v1/alipay/packs` lists now.
    pub sku_id: String,
}

impl CreateAlipayInvoice {
    /// The request for the pack `sku_id`.
    pub fn new(reference: &str, customer_ref: &str, sku_id: &str) -> CreateAlipayInvoice {
        CreateAlipayInvoice {
            reference: reference.to_string(),
            customer_ref: customer_ref.to_string(),
            sku_id: sku_id.to_string(),
        }
    }
}

/// An Alipay invoice, as `POST /v1/alipay/invoices`, `GET /v1/alipay/invoices/{id_or_reference}`,
/// its cancel and the Alipay feed show it.
///
/// The customer pays in Alipay, Alipay adds the pack's points to the customer's balance there, and
/// the gateway drains that balance into the customer's invoice. Credit the points of each drain,
/// once per [`AlipayDrain::id`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlipayInvoice {
    /// `ali_...`
    pub id: String,
    /// The merchant's own id for the payment, echoed.
    pub reference: String,
    /// The merchant's id for the customer, echoed.
    pub customer_ref: String,
    /// Where the invoice is in its life.
    pub status: AlipayInvoiceStatus,
    /// The pack the invoice sells, as it was when the invoice was made.
    pub pack: AlipayPack,
    /// The Alipay link to open. It stops working at `expires_at` and proves no payment.
    pub purchase_url: String,
    /// An Alipay QR image URL to show, which can be empty. It stops working at `expires_at` and
    /// proves no payment.
    pub qr: String,
    /// When the invoice was made, in unix seconds.
    pub created_at: i64,
    /// When the Alipay link ends, in unix seconds.
    pub expires_at: i64,
    /// Until when the invoice takes drains of the customer's balance, in unix seconds: an
    /// `expired` or `cancelled` invoice still turns `paid` on a drain before it.
    pub match_until: i64,
    /// When the first drain was made, null until then.
    pub paid_at: Option<i64>,
    /// The sum of `drains[].points`, null until the first drain.
    pub paid_points: Option<i64>,
    /// Every drain into this invoice, oldest first, empty while nothing was drained. Usually one
    /// of exactly `pack.points`. More points than that, or a second drain, are still the
    /// customer's money: credit them to the same customer, once per drain id. Fewer points than
    /// `pack.points` should not happen: hold the invoice for a person.
    #[serde(default)]
    pub drains: Vec<AlipayDrain>,
    /// The feed position, reassigned on every transition and every drain.
    pub seq: i64,
    /// `true` on the live gateway, `false` on the sandbox.
    pub livemode: bool,
}

impl AlipayInvoice {
    /// The sum of the points of [`AlipayInvoice::drains`], 0 while nothing was drained. The
    /// gateway's `paid_points` is the same sum. A sum past `i64::MAX` saturates there.
    pub fn drained_points(&self) -> i64 {
        self.drains
            .iter()
            .fold(0i64, |sum, drain| sum.saturating_add(drain.points))
    }
}

/// The answer of `GET /v1/alipay/invoices`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlipayInvoicesPage {
    /// The invoices with `seq` above the cursor, ascending.
    pub invoices: Vec<AlipayInvoice>,
    /// The last `seq` of the page, or the cursor when the page is empty.
    pub next_seq: i64,
    /// Whether more follow.
    pub has_more: bool,
}

/// The body of a non-2xx answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    /// The error.
    pub error: ErrorDetail,
}

/// The `error` object of an [`ErrorBody`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDetail {
    /// A snake case code such as `not_found` or `pool_exhausted`. Match on this.
    pub code: String,
    /// A text for a log. Never show it to a customer.
    #[serde(default)]
    pub message: String,
}

/// The ids a deposit webhook carries. It carries nothing else on purpose, so act on a re-fetch of
/// the deposit and never on the webhook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepositRef {
    /// `dep_...`
    pub deposit_id: String,
    /// The deposit key to re-fetch with `GET /v1/deposits/{key}`.
    pub key: String,
    /// The feed position when the event was made.
    pub seq: i64,
}

/// The ids a QRIS invoice webhook carries. Like [`DepositRef`] it carries nothing else on purpose,
/// so act on a re-fetch of the invoice and never on the webhook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrisInvoiceRef {
    /// `qri_...`, the id to re-fetch with `GET /v1/qris/invoices/{id}`.
    pub invoice_id: String,
    /// The merchant's own id for the payment.
    pub reference: String,
    /// The feed position when the event was made.
    pub seq: i64,
}

/// The ids an Alipay invoice webhook carries. Like [`QrisInvoiceRef`] it carries nothing else on
/// purpose, so act on a re-fetch of the invoice and never on the webhook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlipayInvoiceRef {
    /// `ali_...`, the id to re-fetch with `GET /v1/alipay/invoices/{id}`.
    pub invoice_id: String,
    /// The merchant's own id for the payment.
    pub reference: String,
    /// The feed position when the event was made.
    pub seq: i64,
}

/// The ids a subscription webhook carries. Like [`DepositRef`] it carries nothing else on purpose,
/// so act on a re-fetch with `GET /v1/subscription` and never on the webhook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionRef {
    /// `sub_...`
    pub subscription_id: String,
    /// The subscription's version when the event was made. [`Subscription::seq`] is raised by
    /// every change.
    pub seq: i64,
}

/// Where a Kenari Pay for GoPay merchant's subscription is. For display: whether new invoices are
/// accepted is [`Subscription::entitled`], which the gateway decides from the dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    /// No GoPay account is active yet.
    Setup,
    /// Past the launch ceiling, waiting for a place.
    Waitlisted,
    /// In the trial.
    Trialing,
    /// Paid.
    Active,
    /// The trial or the period ended unpaid, and the grace runs.
    PastDue,
    /// New invoices are refused until a payment.
    Lapsed,
    /// Runs to the end of its period with no grace, then lapses.
    Cancelled,
    /// A status this SDK does not know. Read [`Subscription::entitled`].
    #[serde(other)]
    Unknown,
}

impl SubscriptionStatus {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            SubscriptionStatus::Setup => "setup",
            SubscriptionStatus::Waitlisted => "waitlisted",
            SubscriptionStatus::Trialing => "trialing",
            SubscriptionStatus::Active => "active",
            SubscriptionStatus::PastDue => "past_due",
            SubscriptionStatus::Lapsed => "lapsed",
            SubscriptionStatus::Cancelled => "cancelled",
            SubscriptionStatus::Unknown => "unknown",
        }
    }
}

/// The answer of `GET /v1/subscription`: the merchant's Kenari Pay for GoPay subscription. Times
/// are unix seconds, amounts whole rupiah.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    /// `sub_...`
    pub id: String,
    /// Where the subscription is, for display.
    pub status: SubscriptionStatus,
    /// The monthly price, copied when the subscription was made.
    pub price_idr: i64,
    /// When the trial ends, `None` before it starts.
    #[serde(default)]
    pub trial_ends_at: Option<i64>,
    /// The start of the paid period, `None` before the first payment is applied.
    #[serde(default)]
    pub current_period_start: Option<i64>,
    /// The end of the paid period, `None` before the first payment is applied.
    #[serde(default)]
    pub current_period_end: Option<i64>,
    /// When new invoices stop if nothing is paid: the end plus the grace, the end itself once
    /// cancelled. `None` while there is no end.
    #[serde(default)]
    pub grace_ends_at: Option<i64>,
    /// Whether the gateway accepts a new invoice now. `false` means `POST /v1/qris/invoices` with a
    /// new reference answers `402 subscription_inactive`.
    pub entitled: bool,
    /// The best plan's trial was granted at the connect and waits for the account's first live
    /// invoice: no day counts until then, and the dates above are `None`. `false` from a gateway
    /// older than this field.
    #[serde(default)]
    pub trial_held: bool,
    /// Raised by every change. The events carry it.
    pub seq: i64,
    /// Whether this is the live gateway.
    pub livemode: bool,
    /// The plan of each connected QRIS account that has not ended, oldest first. Each account has its
    /// own trial, period and price, and a new invoice goes only to an account whose own plan is
    /// `entitled`. The fields above are the merchant's best plan. Empty before the first account turns
    /// active, and from a gateway older than this field.
    #[serde(default)]
    pub accounts: Vec<SubscriptionAccount>,
}

/// The status of one account's plan in [`Subscription::accounts`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionAccountStatus {
    /// The account's trial runs.
    Trialing,
    /// A paid period (or days given) runs.
    Active,
    /// The paid period ended and the grace runs: the account still takes new invoices until it ends.
    PastDue,
    /// Nothing runs: the account takes no new invoice until it is paid for.
    Lapsed,
    /// A status this SDK does not know. `entitled` is what decides.
    #[serde(other)]
    Unknown,
}

impl SubscriptionAccountStatus {
    /// The name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            SubscriptionAccountStatus::Trialing => "trialing",
            SubscriptionAccountStatus::Active => "active",
            SubscriptionAccountStatus::PastDue => "past_due",
            SubscriptionAccountStatus::Lapsed => "lapsed",
            SubscriptionAccountStatus::Unknown => "unknown",
        }
    }
}

/// One connected QRIS account's plan in [`Subscription::accounts`]. Times are unix seconds, amounts
/// whole rupiah.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionAccount {
    /// The QRIS account, `qra_...`.
    pub account_id: String,
    /// The kind of account.
    pub provider: QrisProvider,
    /// The account's own plan, for display.
    pub status: SubscriptionAccountStatus,
    /// When the account's trial ends, `None` when it had none.
    #[serde(default)]
    pub trial_ends_at: Option<i64>,
    /// The end of the account's paid period, `None` before a payment ran it on.
    #[serde(default)]
    pub period_end: Option<i64>,
    /// The account's monthly price.
    pub price_idr: i64,
    /// Whether a new invoice can go to this account now.
    pub entitled: bool,
    /// The account was turned off, or the subscription cancelled: its plan runs to its end, then ends.
    pub ending: bool,
    /// The account's trial waits for its first live invoice: no day counts until then, and its dates
    /// are `None`. `false` from a gateway older than this field.
    #[serde(default)]
    pub trial_held: bool,
}

/// A webhook event, after [`crate::webhook::verify`] has checked its signature.
///
/// The envelope (`id`, `type`, `created_at`, and `livemode` when the body has it) is read first, and `data` only for a type this SDK
/// knows: the ids of a deposit for a `deposit.*` type, the ids of a QRIS invoice for a
/// `qris_invoice.*` type, the ids of an Alipay invoice for an `alipay_invoice.*` type, the ids of
/// the subscription for a `subscription.*` type. So an event of a type this SDK does not know is
/// still an event, with [`EventType::Unknown`] and none of `deposit`, `qris_invoice`,
/// `alipay_invoice` and `subscription`, whatever its `data` holds.
/// Answer it 2xx and ignore it. A known type whose `data` is not the ids of that type is not an
/// event at all, and fails to decode.
///
/// An `Unknown` event keeps nothing of its type and its `data`, so it serializes as the envelope
/// with the type `unknown` and no `data`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RawWebhookEvent")]
pub struct WebhookEvent {
    /// `evt_...`
    pub id: String,
    /// The event type.
    pub event_type: EventType,
    /// When the event was made, in unix seconds.
    pub created_at: i64,
    /// The object's `livemode`, carried by a `qris_invoice.*` event since the gateway's QRIS test
    /// mode: `Some(false)` for a test invoice, which goes only to the test webhook URL, signed with
    /// the test secret. `None` when the body has none (every other type, and an older gateway). The
    /// re-fetched object's `livemode` is what decides.
    pub livemode: Option<bool>,
    /// The ids of the deposit, `Some` for every deposit type and `None` for every other type. On
    /// the wire this is `data`.
    pub deposit: Option<DepositRef>,
    /// The ids of the QRIS invoice, `Some` for every `qris_invoice.*` type and `None` for every
    /// other type. On the wire this is `data`.
    pub qris_invoice: Option<QrisInvoiceRef>,
    /// The ids of the Alipay invoice, `Some` for every `alipay_invoice.*` type and `None` for
    /// every other type. On the wire this is `data`.
    pub alipay_invoice: Option<AlipayInvoiceRef>,
    /// The ids of the merchant's subscription, `Some` for every `subscription.*` type and `None`
    /// for every other type. On the wire this is `data`.
    pub subscription: Option<SubscriptionRef>,
}

impl Serialize for WebhookEvent {
    /// The envelope, and `data` from whichever of `deposit`, `qris_invoice`, `alipay_invoice` and
    /// `subscription` is set. When more than one is set, which decoding never makes, the first of them in that
    /// order wins.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let has_data = self.deposit.is_some()
            || self.qris_invoice.is_some()
            || self.alipay_invoice.is_some()
            || self.subscription.is_some();
        let fields = 3 + usize::from(has_data) + usize::from(self.livemode.is_some());
        let mut out = serializer.serialize_struct("WebhookEvent", fields)?;
        out.serialize_field("id", &self.id)?;
        out.serialize_field("type", &self.event_type)?;
        out.serialize_field("created_at", &self.created_at)?;
        if let Some(livemode) = self.livemode {
            out.serialize_field("livemode", &livemode)?;
        }
        if let Some(deposit) = &self.deposit {
            out.serialize_field("data", deposit)?;
        } else if let Some(invoice) = &self.qris_invoice {
            out.serialize_field("data", invoice)?;
        } else if let Some(invoice) = &self.alipay_invoice {
            out.serialize_field("data", invoice)?;
        } else if let Some(subscription) = &self.subscription {
            out.serialize_field("data", subscription)?;
        }
        out.end()
    }
}

/// The envelope of a webhook with its `data` still unread, so the type decides how `data` is read.
#[derive(Deserialize)]
struct RawWebhookEvent {
    id: String,
    #[serde(rename = "type")]
    event_type: EventType,
    created_at: i64,
    #[serde(default)]
    livemode: Option<bool>,
    #[serde(default)]
    data: serde_json::Value,
}

impl TryFrom<RawWebhookEvent> for WebhookEvent {
    type Error = &'static str;

    fn try_from(raw: RawWebhookEvent) -> Result<WebhookEvent, Self::Error> {
        let (mut deposit, mut qris_invoice, mut alipay_invoice, mut subscription) =
            (None, None, None, None);
        if raw.event_type.is_deposit() {
            deposit = Some(
                serde_json::from_value(raw.data)
                    .map_err(|_| "a deposit event needs data with deposit_id, key and seq")?,
            );
        } else if raw.event_type.is_qris_invoice() {
            qris_invoice = Some(serde_json::from_value(raw.data).map_err(|_| {
                "a QRIS invoice event needs data with invoice_id, reference and seq"
            })?);
        } else if raw.event_type.is_alipay_invoice() {
            alipay_invoice = Some(serde_json::from_value(raw.data).map_err(|_| {
                "an Alipay invoice event needs data with invoice_id, reference and seq"
            })?);
        } else if raw.event_type.is_subscription() {
            subscription = Some(
                serde_json::from_value(raw.data)
                    .map_err(|_| "a subscription event needs data with subscription_id and seq")?,
            );
        }
        Ok(WebhookEvent {
            id: raw.id,
            event_type: raw.event_type,
            created_at: raw.created_at,
            livemode: raw.livemode,
            deposit,
            qris_invoice,
            alipay_invoice,
            subscription,
        })
    }
}

/// Size and use of one family's pool within a key epoch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolStats {
    /// How many entries were imported.
    pub size: i64,
    /// How many were handed out.
    pub allocated: i64,
}

/// One key epoch of a pool merchant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key {
    /// The epoch number, from 1.
    pub key_epoch: u32,
    /// The attestation public key, 64 hex characters.
    pub attest_pubkey: String,
    /// Whether the epoch still hands out addresses.
    pub status: KeyStatus,
    /// When the epoch was registered, in unix seconds.
    pub created_at: i64,
    /// Pool use per family name. A family with no imported entries is absent.
    #[serde(default)]
    pub pool: BTreeMap<String, PoolStats>,
}

/// The answer of `GET /v1/keys`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keys {
    /// The merchant's key epochs, oldest first.
    pub keys: Vec<Key>,
}

/// One signed entry of a pool file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolEntry {
    /// The index within the epoch.
    pub pool_index: u32,
    /// The address in canonical form.
    pub address: String,
    /// The hex ed25519 attestation.
    pub attestation: String,
}

/// The file `kenari-pay-keys pool` writes and `POST /v1/pool` reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolFile {
    /// The file format version, 2.
    pub version: u32,
    /// The family of every entry.
    pub family: Family,
    /// The key epoch that signed the entries.
    pub key_epoch: u32,
    /// The epoch's attestation public key, 64 hex characters.
    pub attest_pubkey: String,
    /// The entries, in index order.
    pub entries: Vec<PoolEntry>,
}

/// The answer of `POST /v1/pool`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolImported {
    /// How many entries were imported.
    pub imported: u64,
    /// The family of the entries.
    pub family: Family,
    /// The key epoch of the entries.
    pub key_epoch: u32,
    /// The index the next import must start at.
    pub next_index: u64,
}

/// A decimal amount: ASCII digits only, at least one, and it fits in a `u128`.
fn parse_units(text: &str) -> Option<u128> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_plain_decimal_digits() {
        assert_eq!(parse_units("0"), Some(0));
        assert_eq!(parse_units("25000000"), Some(25_000_000));
        assert_eq!(parse_units("007"), Some(7));
        assert_eq!(
            parse_units("340282366920938463463374607431768211455"),
            Some(u128::MAX)
        );
        for bad in [
            "",
            " 5",
            "5 ",
            "+5",
            "-5",
            "1.5",
            "1e6",
            "0x10",
            "١٢",
            "340282366920938463463374607431768211456",
        ] {
            assert_eq!(parse_units(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn an_unknown_word_decodes_to_unknown() {
        let family: Family = serde_json::from_str("\"tron\"").unwrap();
        assert_eq!(family, Family::Unknown);
        let kind: AddressKind = serde_json::from_str("\"safe\"").unwrap();
        assert_eq!(kind, AddressKind::Unknown);
        let status: DepositStatus = serde_json::from_str("\"settled\"").unwrap();
        assert_eq!(status, DepositStatus::Unknown);
        let event: EventType = serde_json::from_str("\"sweep.confirmed\"").unwrap();
        assert_eq!(event, EventType::Unknown);
        let key: KeyStatus = serde_json::from_str("\"paused\"").unwrap();
        assert_eq!(key, KeyStatus::Unknown);
        let invoice: QrisInvoiceStatus = serde_json::from_str("\"refunded\"").unwrap();
        assert_eq!(invoice, QrisInvoiceStatus::Unknown);
        let matched: MatchedBy = serde_json::from_str("\"guess\"").unwrap();
        assert_eq!(matched, MatchedBy::Unknown);
        let provider: QrisProvider = serde_json::from_str("\"ovo\"").unwrap();
        assert_eq!(provider, QrisProvider::Unknown);
        let event: EventType = serde_json::from_str("\"qris_invoice.refunded\"").unwrap();
        assert_eq!(event, EventType::Unknown);
        let event: EventType = serde_json::from_str("\"alipay_invoice.refunded\"").unwrap();
        assert_eq!(event, EventType::Unknown);
        let alipay: AlipayInvoiceStatus = serde_json::from_str("\"draining\"").unwrap();
        assert_eq!(alipay, AlipayInvoiceStatus::Unknown);
        let verdict: QrisCheckVerdict = serde_json::from_str("\"pending\"").unwrap();
        assert_eq!(verdict, QrisCheckVerdict::Unknown);
        let watch: QrisWatch = serde_json::from_str("\"paused\"").unwrap();
        assert_eq!(watch, QrisWatch::Unknown);
        assert!(serde_json::from_str::<QrisCheckVerdict>("1").is_err());
        assert!(serde_json::from_str::<QrisWatch>("null").is_err());
        assert!(serde_json::from_str::<AlipayInvoiceStatus>("1").is_err());
        assert!(serde_json::from_str::<QrisInvoiceStatus>("1").is_err());
        // A value that is not text is still an error, not an `Unknown`.
        assert!(serde_json::from_str::<DepositStatus>("7").is_err());
        assert!(serde_json::from_str::<DepositStatus>("null").is_err());
    }

    #[test]
    fn a_repeat_paid_event_is_a_qris_invoice_event() {
        let event: EventType = serde_json::from_str("\"qris_invoice.repeat_paid\"").unwrap();
        assert_eq!(event, EventType::QrisInvoiceRepeatPaid);
        assert_eq!(event.as_str(), "qris_invoice.repeat_paid");
        assert!(event.is_qris_invoice());
        assert!(!event.is_deposit());
        assert_eq!(
            serde_json::to_string(&event).unwrap(),
            "\"qris_invoice.repeat_paid\""
        );
    }

    fn repeat_invoice() -> QrisInvoice {
        serde_json::from_str(include_str!("../vectors/qris_invoice_paid.json")).unwrap()
    }

    #[test]
    fn an_invoice_from_a_gateway_without_repeats_reads_none() {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../vectors/qris_invoice_paid.json")).unwrap();
        value.as_object_mut().unwrap().remove("repeat_payments");
        let invoice: QrisInvoice = serde_json::from_value(value).unwrap();
        assert!(invoice.repeat_payments.is_empty());
        // And it is written back as an empty list, never left out.
        let back = serde_json::to_value(&invoice).unwrap();
        assert_eq!(back["repeat_payments"], serde_json::json!([]));
    }

    #[test]
    fn an_invoice_without_watch_until_reads_none() {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../vectors/qris_invoice_paid.json")).unwrap();
        assert_eq!(value["watch_until"], serde_json::Value::Null);
        let invoice: QrisInvoice = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(invoice.watch_until, None);
        value.as_object_mut().unwrap().remove("watch_until");
        let invoice: QrisInvoice = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(invoice.watch_until, None);
        value["watch_until"] = serde_json::json!(1_760_790_000);
        let invoice: QrisInvoice = serde_json::from_value(value).unwrap();
        assert_eq!(invoice.watch_until, Some(1_760_790_000));
    }

    #[test]
    fn only_an_exact_repeat_that_was_not_reversed_is_creditable() {
        let invoice = repeat_invoice();
        let exact = invoice.repeat_payments[0].clone();
        assert!(exact.creditable_for(&invoice));
        let reversed = QrisRepeatPayment {
            reversed_at: Some(exact.paid_at + 60),
            ..exact.clone()
        };
        assert!(!reversed.creditable_for(&invoice));
        for amount in [
            invoice.amount_due - 1,
            invoice.amount_due + 1,
            0,
            -invoice.amount_due,
        ] {
            let other = QrisRepeatPayment {
                amount,
                ..exact.clone()
            };
            assert!(!other.creditable_for(&invoice), "amount {amount}");
        }
    }

    fn alipay_invoice() -> AlipayInvoice {
        serde_json::from_str(include_str!("../vectors/alipay_invoice_paid.json")).unwrap()
    }

    #[test]
    fn drained_points_is_the_sum_of_the_drains() {
        let mut invoice = alipay_invoice();
        assert_eq!(invoice.drained_points(), 100_000);
        invoice.drains.push(AlipayDrain {
            id: "ald_2".into(),
            points: 50_000,
            drained_at: invoice.paid_at.unwrap() + 60,
        });
        assert_eq!(invoice.drained_points(), 150_000);
        invoice.drains.clear();
        assert_eq!(invoice.drained_points(), 0);
        invoice.drains = vec![
            AlipayDrain {
                id: "ald_a".into(),
                points: i64::MAX,
                drained_at: 1,
            },
            AlipayDrain {
                id: "ald_b".into(),
                points: 1,
                drained_at: 2,
            },
        ];
        assert_eq!(invoice.drained_points(), i64::MAX);
    }

    #[test]
    fn an_alipay_invoice_from_a_gateway_without_drains_reads_none() {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../vectors/alipay_invoice_paid.json")).unwrap();
        value.as_object_mut().unwrap().remove("drains");
        let invoice: AlipayInvoice = serde_json::from_value(value).unwrap();
        assert!(invoice.drains.is_empty());
        assert_eq!(invoice.drained_points(), 0);
        let back = serde_json::to_value(&invoice).unwrap();
        assert_eq!(back["drains"], serde_json::json!([]));
    }

    #[test]
    fn the_known_words_round_trip() {
        for (word, status) in [
            ("detected", DepositStatus::Detected),
            ("confirmed", DepositStatus::Confirmed),
            ("orphaned", DepositStatus::Orphaned),
            ("reverted", DepositStatus::Reverted),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(
                serde_json::from_str::<DepositStatus>(&json).unwrap(),
                status
            );
            assert_eq!(serde_json::to_string(&status).unwrap(), json);
            assert_eq!(status.as_str(), word);
        }
        for (word, event) in [
            ("deposit.detected", EventType::DepositDetected),
            ("deposit.confirmed", EventType::DepositConfirmed),
            ("deposit.orphaned", EventType::DepositOrphaned),
            ("deposit.reverted", EventType::DepositReverted),
            ("qris_invoice.paid", EventType::QrisInvoicePaid),
            ("qris_invoice.expired", EventType::QrisInvoiceExpired),
            ("qris_invoice.repeat_paid", EventType::QrisInvoiceRepeatPaid),
            ("alipay_invoice.paid", EventType::AlipayInvoicePaid),
            ("alipay_invoice.drained", EventType::AlipayInvoiceDrained),
            ("alipay_invoice.expired", EventType::AlipayInvoiceExpired),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(serde_json::from_str::<EventType>(&json).unwrap(), event);
            assert_eq!(serde_json::to_string(&event).unwrap(), json);
            assert_eq!(event.as_str(), word);
            assert_eq!(event.is_deposit(), word.starts_with("deposit."), "{word}");
            assert_eq!(
                event.is_qris_invoice(),
                word.starts_with("qris_invoice."),
                "{word}"
            );
            assert_eq!(
                event.is_alipay_invoice(),
                word.starts_with("alipay_invoice."),
                "{word}"
            );
        }
        assert!(
            !EventType::Unknown.is_deposit()
                && !EventType::Unknown.is_qris_invoice()
                && !EventType::Unknown.is_alipay_invoice()
        );
        for (word, status) in [
            ("open", AlipayInvoiceStatus::Open),
            ("expired", AlipayInvoiceStatus::Expired),
            ("cancelled", AlipayInvoiceStatus::Cancelled),
            ("paid", AlipayInvoiceStatus::Paid),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(
                serde_json::from_str::<AlipayInvoiceStatus>(&json).unwrap(),
                status
            );
            assert_eq!(serde_json::to_string(&status).unwrap(), json);
            assert_eq!(status.as_str(), word);
        }
        for (word, status) in [
            ("open", QrisInvoiceStatus::Open),
            ("paid", QrisInvoiceStatus::Paid),
            ("expired", QrisInvoiceStatus::Expired),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(
                serde_json::from_str::<QrisInvoiceStatus>(&json).unwrap(),
                status
            );
            assert_eq!(serde_json::to_string(&status).unwrap(), json);
            assert_eq!(status.as_str(), word);
        }
        for (word, matched) in [
            ("feed", MatchedBy::Feed),
            ("operator", MatchedBy::Operator),
            ("merchant", MatchedBy::Merchant),
            ("simulated", MatchedBy::Simulated),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(serde_json::from_str::<MatchedBy>(&json).unwrap(), matched);
            assert_eq!(serde_json::to_string(&matched).unwrap(), json);
            assert_eq!(matched.as_str(), word);
        }
        for (word, provider) in [
            ("gopay", QrisProvider::Gopay),
            ("shopee", QrisProvider::Shopee),
            ("bca", QrisProvider::Bca),
            ("simulated", QrisProvider::Simulated),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(
                serde_json::from_str::<QrisProvider>(&json).unwrap(),
                provider
            );
            assert_eq!(serde_json::to_string(&provider).unwrap(), json);
            assert_eq!(provider.as_str(), word);
        }
        for (word, verdict) in [
            ("paid", QrisCheckVerdict::Paid),
            ("needs_operator", QrisCheckVerdict::NeedsOperator),
            ("cannot_read", QrisCheckVerdict::CannotRead),
            ("not_found", QrisCheckVerdict::NotFound),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(
                serde_json::from_str::<QrisCheckVerdict>(&json).unwrap(),
                verdict
            );
            assert_eq!(serde_json::to_string(&verdict).unwrap(), json);
            assert_eq!(verdict.as_str(), word);
        }
        for (word, watch) in [
            ("started", QrisWatch::Started),
            ("extended", QrisWatch::Extended),
            ("full", QrisWatch::Full),
            ("too_old", QrisWatch::TooOld),
            ("not_needed", QrisWatch::NotNeeded),
        ] {
            let json = format!("\"{word}\"");
            assert_eq!(serde_json::from_str::<QrisWatch>(&json).unwrap(), watch);
            assert_eq!(serde_json::to_string(&watch).unwrap(), json);
            assert_eq!(watch.as_str(), word);
        }
        assert_eq!(Family::Evm.as_str(), "evm");
        assert_eq!(Family::Solana.as_str(), "solana");
        assert_eq!(AddressKind::Pool.as_str(), "pool");
        assert_eq!(AddressKind::Forwarder.as_str(), "forwarder");
    }

    #[test]
    fn a_missing_optional_field_is_none_and_an_unknown_field_is_ignored() {
        let json = r#"{"id":"adr_1","customer_ref":"u","family":"evm","address":"0x00",
            "networks":[],"livemode":false,"created_at":1,"added_by_a_newer_gateway":{"a":1}}"#;
        let address: Address = serde_json::from_str(json).unwrap();
        assert_eq!(address.kind, None);
        assert_eq!(address.forwarder, None);
        assert_eq!(address.key_epoch, None);
        assert_eq!(address.pool_index, None);
        assert_eq!(address.attestation, None);
    }

    #[test]
    fn livemode_and_simulated_are_required() {
        let nets = r#"{"networks":[]}"#;
        assert!(serde_json::from_str::<Networks>(nets).is_err());
        let address = r#"{"id":"adr_1","customer_ref":"u","family":"evm","address":"0x00",
            "networks":[],"created_at":1}"#;
        assert!(serde_json::from_str::<Address>(address).is_err());
    }
}
