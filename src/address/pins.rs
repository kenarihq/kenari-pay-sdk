//! The forwarder factories kenari-pay has deployed, as constants a merchant can pin.
//!
//! A pin is the factory and the implementation of one chain. Pass it to the trust of a merchant
//! with the id of the chain it belongs to, or take every live chain at once with
//! [`Trust::live_forwarders`](super::Trust::live_forwarders). A pin is compiled into this release,
//! never read from the gateway, so a gateway that hands out an address of another factory is
//! refused.

use super::ForwarderPin;

/// Base Sepolia, the sandbox chain (chain id 84532).
///
/// The factory is `0x7bd6793b424c8e01dd7dce50364db20a9587db54` and the implementation is
/// `0x7539fadbe11298643551a501358b138e01efe3f0`, both from `contracts/README.md` of the gateway.
pub const BASE_SEPOLIA: ForwarderPin = ForwarderPin {
    factory: [
        0x7b, 0xd6, 0x79, 0x3b, 0x42, 0x4c, 0x8e, 0x01, 0xdd, 0x7d, 0xce, 0x50, 0x36, 0x4d, 0xb2,
        0x0a, 0x95, 0x87, 0xdb, 0x54,
    ],
    implementation: [
        0x75, 0x39, 0xfa, 0xdb, 0xe1, 0x12, 0x98, 0x64, 0x35, 0x51, 0xa5, 0x01, 0x35, 0x8b, 0x13,
        0x8e, 0x01, 0xef, 0xe3, 0xf0,
    ],
};

/// Base mainnet (chain id 8453), the live gateway's `base`.
///
/// The factory is `0x23336429800b2ae76a6af54515f0a626b58b00b8` and the implementation is
/// `0x251d6ba16d22a6cf4173c959da3affa387ecb61f`, deployed by the live gateway's gas key. The factory answers `IMPLEMENTATION()` with
/// that implementation, and its `addressOf` equals [`super::forwarder::address`] of this pin (read
/// on chain on 2026-11-30, the test below).
pub const BASE: ForwarderPin = ForwarderPin {
    factory: [
        0x23, 0x33, 0x64, 0x29, 0x80, 0x0b, 0x2a, 0xe7, 0x6a, 0x6a, 0xf5, 0x45, 0x15, 0xf0, 0xa6,
        0x26, 0xb5, 0x8b, 0x00, 0xb8,
    ],
    implementation: [
        0x25, 0x1d, 0x6b, 0xa1, 0x6d, 0x22, 0xa6, 0xcf, 0x41, 0x73, 0xc9, 0x59, 0xda, 0x3a, 0xff,
        0xa3, 0x87, 0xec, 0xb6, 0x1f,
    ],
};

/// Polygon PoS (chain id 137), the live gateway's `polygon`: the same factory and implementation as
/// [`BASE`]. The factory is created through the deterministic deployment proxy, so its address is
/// bound to its code and constructor arguments, and its `addressOf` here gave the same address as on
/// Base on 2026-11-30.
pub const POLYGON: ForwarderPin = BASE;

/// Every chain of the live gateway that makes forwarder addresses, by its chain id, with its pin.
pub const LIVE: [(&str, ForwarderPin); 2] = [("base", BASE), ("polygon", POLYGON)];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::forwarder::{address, keccak256};

    /// A wrong live pin refuses every live forwarder address. This one holds the pin to what the
    /// factories answered on chain: `addressOf(0x9e61588b8fc1e632451bacbf7ee477ccbf7669dd, 0,
    /// keccak256("kenari-pay pin check 2026-11-30"))` was this address on Base and on Polygon on
    /// 2026-11-30.
    #[test]
    fn the_live_pins_compute_the_address_the_factories_answer() {
        let payout = hex::decode("9e61588b8fc1e632451bacbf7ee477ccbf7669dd").unwrap();
        let payout: [u8; 20] = payout.try_into().unwrap();
        let salt = keccak256(b"kenari-pay pin check 2026-11-30");
        for (chain, pin) in LIVE {
            let got = address(&pin.factory, &pin.implementation, &payout, 0, &salt).unwrap();
            assert_eq!(
                hex::encode(got),
                "8dd835bd655b546632e0213781d742dd71ffcdab",
                "{chain}"
            );
        }
    }
}
