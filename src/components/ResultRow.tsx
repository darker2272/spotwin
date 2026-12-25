import { motion } from "framer-motion";
import { AppWindow, Calculator, ChevronRight, Command, Copy, Play } from "lucide-react";
import type { UiResult } from "../lib/types";

interface ResultRowProps {
  item: UiResult;
  active: boolean;
  onClick: () => void;
  onHover: () => void;
}

export default function ResultRow({ item, active, onClick, onHover }: ResultRowProps) {
  const Icon = item.kind === "calculator"
    ? Calculator
    : item.kind === "command"
      ? Command
      : AppWindow;

  return (
    <motion.button
      layout
      whileTap={{ scale: 0.985 }}
      type="button"
      className={`result-row ${active ? "active" : ""}`}
      onClick={onClick}
      onMouseEnter={onHover}
      initial={{ opacity: 0, y: 4 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -3 }}
      transition={{ duration: 0.11, ease: [0.2, 0.75, 0.25, 1] }}
    >
      <motion.span
        className={`result-icon ${item.kind}`}
        animate={{ scale: active ? 1.06 : 1 }}
        transition={{ duration: 0.12 }}
      >
        <Icon size={18} strokeWidth={1.8} />
      </motion.span>
      <span className="result-copy">
        <span className="result-title">{item.title}</span>
        <span className="result-subtitle">{item.subtitle}</span>
      </span>
      <motion.span
        className="result-action"
        animate={{ scale: active ? 1.12 : 1, x: active ? -1 : 0 }}
        transition={{ duration: 0.12 }}
      >
        {item.kind === "calculator" ? <Copy size={15} /> : item.kind === "app" ? <Play size={14} /> : <ChevronRight size={16} />}
      </motion.span>
    </motion.button>
  );
}
