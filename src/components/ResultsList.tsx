import { AnimatePresence, motion } from "framer-motion";
import ResultRow from "./ResultRow";
import type { UiResult } from "../lib/types";

interface ResultsListProps {
  items: UiResult[];
  selectedIndex: number;
  onSelect: (item: UiResult) => void;
  onHover: (index: number) => void;
}

export default function ResultsList({ items, selectedIndex, onSelect, onHover }: ResultsListProps) {
  if (items.length === 0) return null;

  return (
    <motion.div layout className="results-wrap">
      <div className="section-label">РЕЗУЛЬТАТЫ</div>
      <motion.div layout className="results-list">
        <AnimatePresence initial={false} mode="popLayout">
          {items.map((item, index) => (
            <ResultRow
              key={item.id}
              item={item}
              active={index === selectedIndex}
              onClick={() => onSelect(item)}
              onHover={() => onHover(index)}
            />
          ))}
        </AnimatePresence>
      </motion.div>
    </motion.div>
  );
}
