export interface PairingOffer {
  token: string;
  fingerprint: string;
}

const TOKEN = /^[A-Za-z0-9_-]{22}$/;
const FINGERPRINT = /^[A-Za-z0-9_-]{14}$/;

export function parseHash(hash: string): PairingOffer | null {
  const params = new URLSearchParams(hash.replace(/^#/, ''));
  const tokens = params.getAll('pair');
  const fingerprints = params.getAll('k');
  if (tokens.length !== 1 || fingerprints.length !== 1) return null;
  const [token] = tokens as [string];
  const [fingerprint] = fingerprints as [string];
  if (!TOKEN.test(token) || !FINGERPRINT.test(fingerprint)) return null;
  return { token, fingerprint };
}
