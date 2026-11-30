import { describe, expect, it } from 'vitest';
import type { FetchImpl } from './api';
import { USE_MOCK } from './config';
import {
  addressHrpForNetwork,
  FAUCET_UNAVAILABLE,
  faucetErrorKey,
  fetchFaucetStatus,
  isValidFaucetAddress,
  normalizeAddress,
  requestFaucet,
} from './faucet';
import { en, id } from './i18n';

/** Alamat regtest sungguhan jaringan demo (kantong Faucet treasury dan layanan faucet). */
const POCKET = 'rzvrg1qyxnvc28tl47kpamrex8z9sfws78ude9leyks6wjy32qd60y83y6s8cfl7y';
const FAUCET = 'rzvrg1qgjknjtac9n0jv3gvy7ffr76l6pld4kms3nkwzf8kk3204yfqt2qs4jxn6k';
/** Alamat testnet sungguhan dari spesifikasi-format-v0.1.md Bagian 8 (vektor uji BIP340 #0, jenis 0). */
const TESTNET_ADDR = 'tzvrg1qlycg5qvjtrp3qjf5f7zl382j9x6nrjz9sdhenvyxq8c3808qxmusgxrxjr';
/** Alamat mainnet sungguhan, sama vektor uji. */
const MAINNET_ADDR = 'zvrg1qlycg5qvjtrp3qjf5f7zl382j9x6nrjz9sdhenvyxq8c3808qxmush8h94g';
/** URL faucet contoh untuk uji (mewakili `status.faucet_url`, TSK-M72c — tidak lagi konstanta modul). */
const TEST_FAUCET_URL = 'https://demo-faucet.zevrigo.online/api/v1/faucet';

type Call = { url: string; init: RequestInit | undefined };

function fakeFetch(status: number, body: unknown, calls: Call[] = []): FetchImpl {
  return (async (url: RequestInfo | URL, init?: RequestInit) => {
    calls.push({ url: String(url), init });
    return new Response(typeof body === 'string' ? body : JSON.stringify(body), {
      status,
      headers: { 'Content-Type': 'application/json' },
    });
  }) as unknown as FetchImpl;
}

describe('faucet address check (bech32m jenis 0, HRP per jaringan)', () => {
  it('addressHrpForNetwork mengembalikan HRP yang benar, undefined untuk jaringan tidak dikenal', () => {
    expect(addressHrpForNetwork('regtest')).toBe('rzvrg');
    expect(addressHrpForNetwork('testnet')).toBe('tzvrg');
    expect(addressHrpForNetwork('mainnet')).toBe('zvrg');
    expect(addressHrpForNetwork('unknown')).toBeUndefined();
  });

  it('accepts real regtest addresses, trimmed or upper case', () => {
    expect(USE_MOCK).toBe(false);
    expect(isValidFaucetAddress(POCKET, 'regtest')).toBe(true);
    expect(isValidFaucetAddress(FAUCET, 'regtest')).toBe(true);
    expect(isValidFaucetAddress(`  ${POCKET}\n`, 'regtest')).toBe(true);
    expect(isValidFaucetAddress(POCKET.toUpperCase(), 'regtest')).toBe(true);
    expect(normalizeAddress(`  ${POCKET.toUpperCase()} `)).toBe(POCKET);
  });

  it('accepts real testnet and mainnet addresses for their own network', () => {
    expect(isValidFaucetAddress(TESTNET_ADDR, 'testnet')).toBe(true);
    expect(isValidFaucetAddress(MAINNET_ADDR, 'mainnet')).toBe(true);
  });

  it('rejects an address checked against the wrong network (the TSK-M72b bug)', () => {
    // Alamat testnet valid HARUS ditolak bila diperiksa sebagai regtest, dan sebaliknya — ini bug yang diperbaiki:
    // sebelumnya HRP regtest selalu dipakai apa pun jaringannya.
    expect(isValidFaucetAddress(TESTNET_ADDR, 'regtest')).toBe(false);
    expect(isValidFaucetAddress(POCKET, 'testnet')).toBe(false);
    expect(isValidFaucetAddress(MAINNET_ADDR, 'regtest')).toBe(false);
  });

  it('rejects an unknown network outright', () => {
    expect(isValidFaucetAddress(POCKET, 'unknown')).toBe(false);
  });

  it('rejects typos, other networks, other kinds, and wrong lengths', () => {
    const typo = `${POCKET.slice(0, 20)}${POCKET[20] === 'q' ? 'p' : 'q'}${POCKET.slice(21)}`;
    expect(isValidFaucetAddress(typo, 'regtest')).toBe(false);
    expect(isValidFaucetAddress(`t${POCKET.slice(1)}`, 'regtest')).toBe(false);
    expect(isValidFaucetAddress(`rzvrg1p${POCKET.slice(7)}`, 'regtest')).toBe(false);
    expect(isValidFaucetAddress(POCKET.slice(0, -1), 'regtest')).toBe(false);
    expect(isValidFaucetAddress(`${POCKET}q`, 'regtest')).toBe(false);
    expect(isValidFaucetAddress(POCKET.replace('y', 'b'), 'regtest')).toBe(false);
    expect(isValidFaucetAddress('', 'regtest')).toBe(false);
  });
});

describe('faucet requests', () => {
  it('posts the normalized address to the given faucetUrl, without cookies or referrer', async () => {
    const calls: Call[] = [];
    const payout = {
      txid: 'ab'.repeat(32),
      address: POCKET,
      amount: '100000000000000000000',
      amount_zvrg: '100',
      fee: '189',
    };
    const result = await requestFaucet(
      TEST_FAUCET_URL,
      ` ${POCKET.toUpperCase()} `,
      fakeFetch(200, payout, calls)
    );
    expect(result).toEqual({ ok: true, data: payout });
    expect(calls).toHaveLength(1);
    expect(calls[0].url).toBe(TEST_FAUCET_URL);
    expect(calls[0].init?.method).toBe('POST');
    expect(calls[0].init?.body).toBe(JSON.stringify({ address: POCKET }));
    expect(calls[0].init?.credentials).toBe('omit');
    expect(calls[0].init?.referrerPolicy).toBe('no-referrer');
  });

  it('posts to a DIFFERENT faucetUrl when given one (TSK-M72c: not a fixed module constant)', async () => {
    const calls: Call[] = [];
    const testnetUrl = 'https://testnet-faucet.zevrigo.online/api/v1/faucet';
    await requestFaucet(testnetUrl, POCKET, fakeFetch(200, { ok: true }, calls));
    expect(calls[0].url).toBe(testnetUrl);
  });

  it('returns faucet_unavailable without calling fetch when faucetUrl is null', async () => {
    const calls: Call[] = [];
    const result = await requestFaucet(null, POCKET, fakeFetch(200, {}, calls));
    expect(result).toEqual({
      ok: false,
      failure: { kind: 'http', status: 0, error: FAUCET_UNAVAILABLE },
    });
    expect(calls).toHaveLength(0);
    const statusResult = await fetchFaucetStatus(null, fakeFetch(200, {}, calls));
    expect(statusResult).toEqual({
      ok: false,
      failure: { kind: 'http', status: 0, error: FAUCET_UNAVAILABLE },
    });
    expect(calls).toHaveLength(0);
  });

  it('maps faucet error codes, bad JSON, and network failures', async () => {
    const limited = await requestFaucet(
      TEST_FAUCET_URL,
      POCKET,
      fakeFetch(429, { error: 'visitor_limit', message: 'x' })
    );
    expect(limited).toEqual({
      ok: false,
      failure: { kind: 'http', status: 429, error: 'visitor_limit' },
    });
    if (!limited.ok) {
      expect(faucetErrorKey(limited.failure)).toBe('faucetErrVisitorLimit');
    }
    const broken = await requestFaucet(TEST_FAUCET_URL, POCKET, fakeFetch(502, '<html>'));
    expect(broken.ok).toBe(false);
    if (!broken.ok) {
      expect(broken.failure.kind).toBe('format');
      expect(faucetErrorKey(broken.failure)).toBe('faucetErrUnavailable');
    }
    const offline = await requestFaucet(
      TEST_FAUCET_URL,
      POCKET,
      (async () => {
        throw new TypeError('Failed to fetch');
      }) as unknown as FetchImpl
    );
    expect(offline).toEqual({
      ok: false,
      failure: { kind: 'network', message: 'Failed to fetch' },
    });
  });

  it('reads the faucet status with GET', async () => {
    const calls: Call[] = [];
    const status = {
      network: 'regtest',
      address: FAUCET,
      amount: '100000000000000000000',
      amount_zvrg: '100',
      balance: '0',
      balance_zvrg: '0',
      daily_limit: 100,
      remaining_today: 100,
      synced: true,
      ready: false,
      resets_at_utc: '00:00',
    };
    const result = await fetchFaucetStatus(TEST_FAUCET_URL, fakeFetch(200, status, calls));
    expect(result).toEqual({ ok: true, data: status });
    expect(calls[0].init?.method).toBe('GET');
    expect(calls[0].init?.body).toBeUndefined();
  });

  it('has a text for every faucet error code in both languages', () => {
    const codes = [
      'bad_address',
      'own_address',
      'visitor_limit',
      'address_limit',
      'daily_limit',
      'empty',
      'busy',
      'rate_limited',
      'node_unreachable',
      'internal',
    ];
    const keys = codes.map((error) => faucetErrorKey({ kind: 'http', status: 400, error }));
    expect(new Set(keys).size).toBe(9);
    for (const key of keys) {
      expect(id[key].length).toBeGreaterThan(0);
      expect(en[key].length).toBeGreaterThan(0);
    }
  });
});
