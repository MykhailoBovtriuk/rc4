import { describe, expect, it } from 'vitest';
import { errorKey } from '../src/shared/ui/Shell.tsx';

describe('errorKey', () => {
  it('says the remote is paused when the computer paused it', () => {
    expect(errorKey({ code: 'PERMISSION', permission: 'paused', seq: 1 })).toBe('toastPaused');
  });
  it('asks for Accessibility on other permission errors', () => {
    expect(errorKey({ code: 'PERMISSION', permission: 'accessibility', seq: 1 })).toBe('toastPermission');
  });
});
