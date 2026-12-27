import { useEffect, useState } from "react";

/** The value once it stops changing, so that a search does not run at each letter. */
export function useSettled<Value>(value: Value, delay = 350): Value {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), delay);
    return () => clearTimeout(timer);
  }, [value, delay]);
  return settled;
}
