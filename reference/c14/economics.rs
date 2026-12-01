//! E5 candidate public, host-only integer accounting. Not a custody or authorization program.
//! No wallet, network, proof, account or on-chain APIs. Never deploy this crate.
#![forbid(unsafe_code)]
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
compile_error!("E5 is an isolated host accounting candidate; no circuit or on-chain target");

pub const SUPPLY: u64 = 1_000_000_000_000_000;
pub const VBASE: u64 = 76_923_076_900_000;
pub const VQUOTE: u64 = 32_307_692_307;
pub const K: u128 = 34_792_899_406_792_899_408_300_000;
pub const THRESHOLD: u64 = 88_576_623_264;
pub const GRAD_BASE: u64 = 210_896_722_074_316;
const BPS: u128 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Curve, Ready, Pool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { InvalidTier, Stale, Phase, Dust, Slippage, InsufficientBase, InsufficientFees, Locked, Overflow, Invariant }
/// Abstract accounting categories, never recipient identities or authorization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeeRole { Creator, Platform }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Buy { max_quote: u64, min_base: u64 },
    Sell { max_base: u64, min_quote: u64 },
    Graduate,
    RedeemGenesis,
    /// Pure hypothetical accounting of a fee payout. Never authorizes a payment.
    PreviewFeeClaim { role: FeeRole, amount: u64 },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Receipt {
    pub base_in: u64,
    pub base_out: u64,
    pub quote_in: u64,
    pub quote_out: u64,
    pub unused_base: u64,
    pub unused_quote: u64,
    pub fee: u64,
    pub creator_delta: u64,
    pub platform_delta: u64,
    pub creator_claim: u64,
    pub platform_claim: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub tier: u16,
    pub phase: Phase,
    pub version: u64,
    pub base: u64,
    pub quote: u64,
    pub creator: u64,
    pub platform: u64,
    pub carry: u8,
    /// Lifetime hypothetical payouts; outstanding liabilities are creator/platform.
    pub creator_paid: u128,
    pub platform_paid: u128,
}
/// Private state representation. No state import or privileged setters in E5.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State(Snapshot);
fn narrow(n: u128) -> Result<u64, Error> { u64::try_from(n).map_err(|_| Error::Overflow) }
fn add(a: u64, b: u64) -> Result<u64, Error> { a.checked_add(b).ok_or(Error::Overflow) }
fn sub(a: u64, b: u64) -> Result<u64, Error> { a.checked_sub(b).ok_or(Error::Invariant) }
fn ceildiv(n: u128, d: u128) -> Result<u128, Error> {
    if d == 0 { return Err(Error::Invariant); }
    Ok(n / d + if n % d != 0 { 1 } else { 0 })
}
fn tier_ok(t: u16) -> bool { matches!(t, 200 | 300 | 400) }
fn fee(gross: u64, tier: u16) -> Result<u64, Error> {
    if !tier_ok(tier) { return Err(Error::InvalidTier); }
    narrow(ceildiv(u128::from(gross) * u128::from(tier), BPS)?)
}
fn gross_for_net(net: u64, tier: u16) -> Result<u64, Error> {
    if !tier_ok(tier) { return Err(Error::InvalidTier); }
    narrow(ceildiv(u128::from(net) * BPS, BPS - u128::from(tier))?)
}
/// Canonical curve inventory at real quote reserve q. No virtual quantity is an asset.
pub fn canonical_base(q: u64) -> Result<u64, Error> {
    if q > THRESHOLD { return Err(Error::Invariant); }
    sub(narrow(ceildiv(K, u128::from(VQUOTE) + u128::from(q))?)?, VBASE)
}
impl State {
    pub fn new(tier: u16) -> Result<Self, Error> {
        if !tier_ok(tier) { return Err(Error::InvalidTier); }
        let s = Self(Snapshot { tier, phase: Phase::Curve, version: 0, base: SUPPLY, quote: 0, creator: 0, platform: 0, carry: 0, creator_paid: 0, platform_paid: 0 });
        s.check()?;
        Ok(s)
    }
    pub fn snapshot(&self) -> Snapshot { self.0 }
    pub fn accounted_quote(&self) -> Result<u64, Error> {
        add(add(self.0.quote, self.0.creator)?, self.0.platform)
    }
    fn check(&self) -> Result<(), Error> {
        let s = self.0;
        if !tier_ok(s.tier) || s.base == 0 || s.base > SUPPLY || s.carry > 9 { return Err(Error::Invariant); }
        // Include lifetime payouts in the split; claims never reset rounding carry.
        let creator = u128::from(s.creator).checked_add(s.creator_paid).ok_or(Error::Overflow)?;
        let platform = u128::from(s.platform).checked_add(s.platform_paid).ok_or(Error::Overflow)?;
        let total = creator.checked_add(platform).ok_or(Error::Overflow)?;
        // Avoid overflowing 3 * total at extreme lifetime counts.
        let creator_expected = (total / 10) * 3 + ((total % 10) * 3) / 10;
        let carry_expected = ((total % 10) * 3) % 10;
        if creator != creator_expected || u128::from(s.carry) != carry_expected { return Err(Error::Invariant); }
        self.accounted_quote()?;
        match s.phase {
            Phase::Curve => if s.quote >= THRESHOLD || s.base != canonical_base(s.quote)? { return Err(Error::Invariant); },
            Phase::Ready => if s.quote != THRESHOLD || s.base != GRAD_BASE { return Err(Error::Invariant); },
            Phase::Pool => if s.quote == 0 { return Err(Error::Invariant); },
        }
        Ok(())
    }
    /// Pure preview of one state transition: errors never mutate the prior state.
    /// expected_version is only an arithmetic guard, NOT authenticated state.
    /// E5 assumes zero external deductions; fee previews have no authentication, signer or transaction methods.
    pub fn apply(&self, expected_version: u64, action: Action) -> Result<(Self, Receipt), Error> {
        self.check()?;
        if expected_version != self.0.version { return Err(Error::Stale); }
        let old = self.0;
        let mut next = self.clone();
        let mut r = Receipt::default();
        match action {
            Action::RedeemGenesis => return Err(Error::Locked),
            Action::PreviewFeeClaim { role, amount } => {
                if amount == 0 { return Err(Error::Dust); }
                match role {
                    FeeRole::Creator => {
                        if amount > old.creator { return Err(Error::InsufficientFees); }
                        next.0.creator = sub(old.creator, amount)?;
                        next.0.creator_paid = old.creator_paid.checked_add(u128::from(amount)).ok_or(Error::Overflow)?;
                        r.creator_claim = amount;
                    }
                    FeeRole::Platform => {
                        if amount > old.platform { return Err(Error::InsufficientFees); }
                        next.0.platform = sub(old.platform, amount)?;
                        next.0.platform_paid = old.platform_paid.checked_add(u128::from(amount)).ok_or(Error::Overflow)?;
                        r.platform_claim = amount;
                    }
                }
                r.quote_out = amount;
            },
            Action::Graduate => {
                if old.phase != Phase::Ready { return Err(Error::Phase); }
                next.0.phase = Phase::Pool; // No fee, burn or reserve movement.
            }
            Action::Buy { max_quote, min_base } => {
                if old.phase == Phase::Ready { return Err(Error::Phase); }
                let accepted = match old.phase {
                    Phase::Curve => max_quote.min(gross_for_net(sub(THRESHOLD, old.quote)?, old.tier)?),
                    Phase::Pool => max_quote,
                    Phase::Ready => return Err(Error::Phase),
                };
                let f = fee(accepted, old.tier)?;
                let net = sub(accepted, f)?;
                if net == 0 { return Err(Error::Dust); }
                next.0.quote = add(old.quote, net)?;
                next.0.base = if old.phase == Phase::Curve {
                    canonical_base(next.0.quote)?
                } else {
                    narrow(ceildiv(u128::from(old.base) * u128::from(old.quote), u128::from(next.0.quote))?)?
                };
                let out = sub(old.base, next.0.base)?;
                if out == 0 { return Err(Error::Dust); }
                if out < min_base { return Err(Error::Slippage); }
                r.base_out = out; r.quote_in = accepted; r.unused_quote = sub(max_quote, accepted)?; r.fee = f;
                if old.phase == Phase::Curve && next.0.quote == THRESHOLD { next.0.phase = Phase::Ready; }
            }
            Action::Sell { max_base, min_quote } => {
                if old.phase == Phase::Ready { return Err(Error::Phase); }
                if max_base == 0 { return Err(Error::Dust); }
                if max_base > sub(SUPPLY, old.base)? { return Err(Error::InsufficientBase); }
                let (base, quote) = if old.phase == Phase::Curve {
                    // Largest gross quote output whose canonical base cost fits max_base.
                    // This allows a partially accepted sell without breaking canonical inventory.
                    let (mut lo, mut hi) = (0u64, old.quote);
                    while lo < hi {
                        let mid = lo + (hi - lo) / 2 + (hi - lo) % 2;
                        let need = sub(canonical_base(sub(old.quote, mid)?)?, old.base)?;
                        if need <= max_base { lo = mid; } else { hi = mid - 1; }
                    }
                    let q = sub(old.quote, lo)?;
                    (canonical_base(q)?, q)
                } else {
                    let b = add(old.base, max_base)?;
                    (b, narrow(ceildiv(u128::from(old.base) * u128::from(old.quote), u128::from(b))?)?)
                };
                let gross = sub(old.quote, quote)?;
                let f = fee(gross, old.tier)?;
                let net = sub(gross, f)?;
                let used = sub(base, old.base)?;
                if net == 0 || used == 0 { return Err(Error::Dust); }
                if net < min_quote { return Err(Error::Slippage); }
                next.0.base = base; next.0.quote = quote;
                r.base_in = used; r.quote_out = net; r.unused_base = sub(max_base, used)?; r.fee = f;
            }
        }
        let scaled = u128::from(r.fee) * 3 + u128::from(old.carry);
        r.creator_delta = narrow(scaled / 10)?;
        r.platform_delta = sub(r.fee, r.creator_delta)?;
        next.0.carry = (scaled % 10) as u8;
        next.0.creator = add(next.0.creator, r.creator_delta)?;
        next.0.platform = add(next.0.platform, r.platform_delta)?;
        next.0.version = add(old.version, 1)?;
        next.check()?;
        // Reconcile using wider arithmetic; fee liabilities are never reserve principal.
        if u128::from(old.base) + u128::from(r.base_in) != u128::from(next.0.base) + u128::from(r.base_out)
            || u128::from(self.accounted_quote()?) + u128::from(r.quote_in) != u128::from(next.accounted_quote()?) + u128::from(r.quote_out) {
            return Err(Error::Invariant);
        }
        if old.phase == Phase::Pool && u128::from(next.0.base) * u128::from(next.0.quote) < u128::from(old.base) * u128::from(old.quote) {
            return Err(Error::Invariant);
        }
        Ok((next, r))
    }
}
