import { describe, expect, it } from 'vitest';
import { parseHash } from '../src/lib/pairing/parseHash.ts';

describe('parseHash', () => {
  it('reads the token and the fingerprint', () => {
    expect(parseHash('#pair=AAAAAAAAAAAAAAAAAAAAAA&k=BBBBBBBBBBBBBB')).toEqual({
      token: 'AAAAAAAAAAAAAAAAAAAAAA',
      fingerprint: 'BBBBBBBBBBBBBB',
    });
  });

  it('accepts base64url characters and any order', () => {
    expect(parseHash('#k=ab-_CDEFGHIJKL&pair=-_AAAAAAAAAAAAAAAAAAAA')).toEqual({
      token: '-_AAAAAAAAAAAAAAAAAAAA',
      fingerprint: 'ab-_CDEFGHIJKL',
    });
  });

  it.each([
    '',
    '#',
    '#pair=AAAAAAAAAAAAAAAAAAAAAA',
    '#k=BBBBBBBBBBBBBB',
    '#pair=AAAA&k=BBBBBBBBBBBBBB',
    '#pair=AAAAAAAAAAAAAAAAAAAAAA&k=BBBB',
    '#pair=AAAAAAAAAAAAAAAAAAAA+/&k=BBBBBBBBBBBBBB',
    '#pair=AAAAAAAAAAAAAAAAAAAAAA&k=BBBBBBBBBBBBBB&pair=CCCCCCCCCCCCCCCCCCCCCC',
  ])('rejects %j', (hash) => {
    expect(parseHash(hash)).toBeNull();
  });
});
