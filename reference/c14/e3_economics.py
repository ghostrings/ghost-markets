#!/usr/bin/env python3
"""Offline public arithmetic specification. No wallets, proofs, RPC, or settlement.
Candidate constant-product sizing and rounding, NOT approved production policy.
"""
from dataclasses import asdict, dataclass
from fractions import Fraction
import json

U64_MAX = (1 << 64) - 1
BPS = 10_000
TIERS = (200, 300, 400)
TOKEN_DECIMALS = 6
QUOTE_DECIMALS = 9
SUPPLY = 1_000_000_000 * 10**TOKEN_DECIMALS
START_FDV = 30 * 10**QUOTE_DECIMALS
TARGET_FDV = 420 * 10**QUOTE_DECIMALS
FDV_TOLERANCE = 1_000  # proposed, in lamports of nominal FDV, not actual reserve

def require(ok, why):
    if not ok:
        raise ValueError(why)


def u64(value):
    require(type(value) is int and 0 <= value <= U64_MAX, 'expected u64 integer')
    return value


def ceildiv(a, b):
    require(a >= 0 and b > 0, 'invalid division')
    return (a + b - 1) // b


def check_tier(tier):
    require(type(tier) is int and tier in TIERS, 'unsupported immutable fee tier')
    return tier


def quote_fee(gross, tier):
    """Proposed fee rounding from V41: round up in the quote asset."""
    return ceildiv(u64(gross) * check_tier(tier), BPS)


def gross_for_net(net, tier):
    """Smallest gross quote amount providing exactly net after fee."""
    return u64(ceildiv(u64(net) * BPS, BPS - check_tier(tier)))


@dataclass(frozen=True)
class Split:
    gross_fee: int
    external_fee: int
    creator: int
    platform: int
    carry_tenths: int


def split_fee(fee, external_fee=0, carry_tenths=0):
    """30/70 of distributable fee, with proposed cumulative rounding carry.

    external_fee is a mathematical input only, not a verified or authorized
    protocol expense. No external obligation is assumed by the profile.
    Carry is a fractional entitlement in tenths of a base unit, not an asset.
    Maintain it per market/quote asset across graduation in a real implementation.
    """
    fee, external_fee = u64(fee), u64(external_fee)
    require(external_fee <= fee, 'external deduction exceeds trading fee')
    require(type(carry_tenths) is int and 0 <= carry_tenths <= 9, 'invalid rounding carry')
    distributable = fee - external_fee
    creator, carry = divmod(3 * distributable + carry_tenths, 10)
    return Split(fee, external_fee, creator, distributable - creator, carry)


@dataclass(frozen=True)
class Profile:
    supply_units: int
    virtual_base_units: int
    virtual_quote_lamports: int
    invariant: int
    graduation_net_lamports: int
    graduation_base_units: int
    sold_base_units: int


def derive_profile():
    """Single ideal CP curve, no burn, no migration charge.

    Initial effective base X0 = (P1/P0)/(P1/P0-1)*S = 14S/13
    for ideal price continuity when the remaining physical base and collected
    physical quote go into the pool. Round X0 DOWN to a multiple of the reduced
    starting-price denominator so initial nominal FDV is exact. Q threshold is
    the smallest integer for which the canonical curve price reaches target.
    Canonical remaining base at Q = ceil(K/(Y0+Q)) - virtual_base.
    This is sizing arithmetic, not a discrete swap-state transition engine.
    """
    initial_price = Fraction(START_FDV, SUPPLY)
    ideal_x = Fraction(TARGET_FDV * SUPPLY, TARGET_FDV - START_FDV)
    grid = initial_price.denominator
    x0 = (ideal_x.numerator // ideal_x.denominator // grid) * grid
    y0 = x0 * initial_price.numerator // initial_price.denominator
    v = x0 - SUPPLY
    k = x0 * y0
    def effective_base(q):
        return ceildiv(k, y0 + q)
    def at_target(q):
        return (y0 + q) * SUPPLY >= TARGET_FDV * effective_base(q)
    lo, hi = 0, TARGET_FDV
    require(at_target(hi), 'unreachable target')
    while lo < hi:
        mid = (lo + hi) // 2
        if at_target(mid): hi = mid
        else: lo = mid + 1
    q = lo
    b = effective_base(q) - v
    for n in (x0, y0, v, q, b, SUPPLY-b): u64(n)
    require(v > 0 and 0 < b < SUPPLY and q > 0, 'invalid candidate inventory')
    require(at_target(q) and not at_target(q-1), 'not minimal crossing')
    require(Fraction(y0 * SUPPLY, x0) == START_FDV, 'starting valuation drift')
    curve_fdv = Fraction((y0+q)*SUPPLY, b+v)
    pool_fdv = Fraction(q*SUPPLY, b)
    require(abs(curve_fdv - TARGET_FDV) <= FDV_TOLERANCE, 'curve endpoint drift')
    require(abs(pool_fdv - TARGET_FDV) <= FDV_TOLERANCE, 'pool endpoint drift')
    require(abs(curve_fdv - pool_fdv) <= FDV_TOLERANCE, 'graduation price gap')
    return Profile(SUPPLY, v, y0, k, q, b, SUPPLY-b)


PROFILE = derive_profile()


def canonical_base(q):
    q = u64(q)
    require(q <= PROFILE.graduation_net_lamports, 'quote outside reference curve')
    return ceildiv(PROFILE.invariant, PROFILE.virtual_quote_lamports + q) - PROFILE.virtual_base_units


def cap_final_buy(requested_gross, current_net_quote, tier):
    """Reference sizing only: cap a quote input at the net graduation gap.
    Return a breakdown, not an executable instruction or promise of fill.
    """
    requested_gross, current_net_quote = u64(requested_gross), u64(current_net_quote)
    check_tier(tier)
    require(current_net_quote < PROFILE.graduation_net_lamports, 'curve already complete or invalid')
    gap = PROFILE.graduation_net_lamports - current_net_quote
    accepted = min(requested_gross, gross_for_net(gap, tier))
    fee = quote_fee(accepted, tier)
    net = accepted - fee
    require(net > 0, 'zero net contribution')
    require(net <= gap, 'net quote crosses target')
    return {'accepted_gross':accepted, 'unaccepted_gross':requested_gross-accepted,
            'trading_fee':fee, 'net_principal':net,
            'candidate_ready':net == gap}


def graduation_reference():
    """Ideal inventory identity. No burn, no fees taken from principal.
    Accrued fee liabilities remain separate and are not included in this sizing.
    This does not check a live pool, create LP tokens or enforce a lock.
    """
    p = PROFILE
    return {'sold_base_units':p.sold_base_units,
            'locked_pool_base_units':p.graduation_base_units,
            'locked_pool_quote_lamports':p.graduation_net_lamports,
            'base_burn_units':0, 'migration_fee_lamports':0,
            'launch_liquidity_lock_bps_required':10_000}


def report():
    p = PROFILE
    # Decimal presentation using integer arithmetic; not used for calculations.
    def decimal(x, places=12):
        sign = '-' if x < 0 else ''
        x = abs(x)
        scaled = x.numerator * 10**places // x.denominator
        return f'{sign}{scaled//10**places}.{scaled%10**places:0{places}d}'
    curve = Fraction((p.virtual_quote_lamports+p.graduation_net_lamports)*SUPPLY,p.graduation_base_units+p.virtual_base_units)
    pool = Fraction(p.graduation_net_lamports*SUPPLY,p.graduation_base_units)
    return {'revision':'GHOST V46 E3 R2', 'scope':'OFFLINE_PUBLIC_ECONOMIC_ARITHMETIC_ONLY',
            'owner_product_targets':'CONFIRMED', 'candidate_curve_policy':'PROPOSED_NOT_APPROVED',
            'owner_fee_split':{'creator_pct':30,'platform_pct':70,'basis':'distributable_trading_fees','phases':['curve','pool']},
            'fee_tiers_bps':TIERS, 'token_decimals':TOKEN_DECIMALS, 'quote_decimals':QUOTE_DECIMALS,
            'profile':{k:str(v) for k,v in asdict(p).items()},
            'graduation':{k:str(v) for k,v in graduation_reference().items()},
            'initial_nominal_fdv_sol':'30', 'target_nominal_fdv_sol':'420',
            'candidate_net_graduation_sol':decimal(Fraction(p.graduation_net_lamports,10**9),9),
            'reference_curve_endpoint_fdv_sol':decimal(curve/10**9),
            'reference_pool_opening_fdv_sol':decimal(pool/10**9),
            'reference_fdv_gap_sol':decimal(abs(curve-pool)/10**9),
            'discrete_swap_rounding_and_reachability':'NOT_VALIDATED',
            'external_fee_obligations':'NOT_SPECIFIED',
            'native_custody':'REVIEW_REQUIRED','native_circuit':'UNCHANGED',
            'on_chain_lock':'NOT_IMPLEMENTED_BY_THIS_PACKAGE', 'release':'BLOCKED'}


if __name__ == '__main__':
    print(json.dumps(report(),indent=2,sort_keys=True))
