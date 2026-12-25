import { useCallback, useState } from "react";

export function useKeyboardNav(length: number) {
  const [selectedIndex, setSelectedIndex] = useState(0);

  const move = useCallback((delta: number) => {
    setSelectedIndex((current) => {
      if (length <= 0) return 0;
      return (current + delta + length) % length;
    });
  }, [length]);

  const reset = useCallback(() => setSelectedIndex(0), []);
  const select = useCallback((index: number) => {
    setSelectedIndex(Math.max(0, Math.min(index, Math.max(0, length - 1))));
  }, [length]);

  return { selectedIndex, move, reset, select };
}
