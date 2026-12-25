import { useState } from "react";

/**
 * A field that follows what is stored, also when someone else changes it, until it is edited here.
 * `saved` ends the edit that was sent, not one made meanwhile.
 */
export function useEdit<T>(stored: T) {
  const [edit, setEdit] = useState<{ value: T }>();
  return {
    value: edit ? edit.value : stored,
    edited: edit !== undefined,
    set: (value: T) => setEdit({ value }),
    saved: (sent: T) => setEdit((now) => (now?.value === sent ? undefined : now)),
  };
}
