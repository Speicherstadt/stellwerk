/**
 * A draft after `sent` was saved: only what was changed since stays. Compares by identity, so an
 * edit that replaced an entry while saving is kept.
 */
export function withoutSent<T>(
  current: Readonly<Record<string, T>>,
  sent: Readonly<Record<string, T>>,
): Record<string, T> {
  return Object.fromEntries(
    Object.entries(current).filter(([key, value]) => !(key in sent && sent[key] === value)),
  );
}
