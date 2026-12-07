import { readFileSync } from 'node:fs';
import { Ajv2020 } from 'ajv/dist/2020.js';
import { describe, expect, it } from 'vitest';
import { ACTIONS, encodeCmd } from '../src/index.ts';

const root = new URL('../../../proto/', import.meta.url);
const readJson = (path: string) => JSON.parse(readFileSync(new URL(path, root), 'utf8'));

const schema = readJson('schema/rc4-protocol.schema.json');
const valid: Record<string, { type?: string }> = readJson('fixtures/valid.json');
const invalid: Record<string, { code: string; schemaRejects: boolean; message: unknown }> =
  readJson('fixtures/invalid.json');

const ajv = new Ajv2020({ strict: false, validateFormats: false });
ajv.addSchema(schema);
const validateIncoming = ajv.getSchema(`${schema.$id}#/$defs/Incoming`)!;
const validateOutgoing = ajv.getSchema(`${schema.$id}#/$defs/Outgoing`)!;

const isIncoming = (msg: { type?: string }) => msg.type === 'cmd' || msg.type === 'ping';

describe('valid fixtures', () => {
  it.each(Object.entries(valid))('%s matches the schema', (_, msg) => {
    const validate = isIncoming(msg) ? validateIncoming : validateOutgoing;
    expect(validate(msg), JSON.stringify(validate.errors)).toBe(true);
  });
});

describe('invalid fixtures', () => {
  const schemaRejected = Object.entries(invalid).filter(([, f]) => f.schemaRejects);

  it('has schema-checked cases', () => {
    expect(schemaRejected.length).toBeGreaterThan(0);
  });

  it.each(schemaRejected)('%s fails the schema', (_, fixture) => {
    expect(validateIncoming(fixture.message)).toBe(false);
  });
});

describe('actions', () => {
  it('lists all 38 actions', () => {
    expect(ACTIONS).toHaveLength(38);
    expect(new Set(ACTIONS).size).toBe(38);
  });

  it('has a valid fixture per action', () => {
    for (const action of ACTIONS) expect(valid).toHaveProperty([`cmd-${action}`]);
  });

  it('encodeCmd matches the fixture', () => {
    expect(JSON.parse(encodeCmd(1, 'volume.step', { delta: 0.05 }))).toEqual(valid['cmd-volume.step']);
  });

  it('encodeCmd omits a null id', () => {
    expect(JSON.parse(encodeCmd(null, 'pointer.move', { dx: 12.5, dy: -3 }))).toEqual(valid['cmd-pointer.move']);
  });
});
