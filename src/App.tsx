import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Check, Sparkles } from "lucide-react";
import SearchBar from "./components/SearchBar";
import ResultsList from "./components/ResultsList";
import { useKeyboardNav } from "./hooks/useKeyboardNav";
import { evaluateExpression, formatNumber } from "./lib/calc";
import type { SearchHit, UiResult } from "./lib/types";

const HEIGHT_BASE = 164;
const ROW_HEIGHT = 54;
const MAX_ROWS = 6;

export default function App() {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [apps, setApps] = useState<SearchHit[]>([]);
  const [copied, setCopied] = useState(false);
  const [status, setStatus] = useState("");
  const [indexRevision, setIndexRevision] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const requestId = useRef(0);
  const calcValue = useMemo(() => evaluateExpression(query), [query]);

  const items = useMemo<UiResult[]>(() => {
    const trimmed = query.trim();
    if (trimmed.startsWith(">")) {
      const requested = trimmed.slice(1).trim().toLowerCase();
      const commands: UiResult[] = [
        { id: "command:reload", kind: "command", title: "Пересобрать индекс приложений", subtitle: "> reload · обновить ярлыки", command: "reload" },
        { id: "command:quit", kind: "command", title: "Выйти из SpotWin", subtitle: "> quit · закрыть приложение", command: "quit" },
      ];
      return commands.filter((item) => !requested || item.command?.startsWith(requested));
    }

    const result: UiResult[] = [];
    if (calcValue !== null && trimmed.length > 0) {
      result.push({
        id: "calculator:result",
        kind: "calculator",
        title: formatNumber(calcValue),
        subtitle: `Вычислить: ${trimmed} · Enter или Ctrl+C — копировать`,
        value: calcValue,
      });
    }
    result.push(...apps.map((app) => ({
      id: app.id,
      kind: "app" as const,
      title: app.title,
      subtitle: app.subtitle,
    })));
    return result.slice(0, MAX_ROWS);
  }, [apps, calcValue, query]);

  const { selectedIndex, move, reset, select } = useKeyboardNav(items.length);

  useEffect(() => {
    const currentRequest = ++requestId.current;
    if (query.trim().startsWith(">")) {
      setApps([]);
      reset();
      return;
    }
    void invoke<SearchHit[]>("search_apps", { query })
      .then((hits) => {
        if (requestId.current === currentRequest) {
          setApps(hits);
          reset();
        }
      })
      .catch((error: unknown) => {
        console.error("SpotWin search failed", error);
      });
  }, [indexRevision, query, reset]);

  useEffect(() => {
    if (!open) return;
    const nextHeight = Math.min(HEIGHT_BASE + Math.min(items.length, MAX_ROWS) * ROW_HEIGHT, 590);
    void invoke("set_window_height", { height: nextHeight }).catch(console.error);
  }, [items.length, open]);

  useEffect(() => {
    let unlistenShown: (() => void) | undefined;
    let unlistenWillHide: (() => void) | undefined;
    let unlistenHidden: (() => void) | undefined;
    let unlistenIndex: (() => void) | undefined;
    void listen("spotwin:shown", () => {
      setOpen(true);
      setQuery("");
      setStatus("");
      setCopied(false);
      reset();
      window.setTimeout(() => inputRef.current?.focus(), 24);
    }).then((fn) => { unlistenShown = fn; });
    void listen("spotwin:will-hide", () => setOpen(false)).then((fn) => { unlistenWillHide = fn; });
    void listen("spotwin:hidden", () => setOpen(false)).then((fn) => { unlistenHidden = fn; });
    void listen("spotwin:index-updated", () => setIndexRevision((current) => current + 1)).then((fn) => { unlistenIndex = fn; });
    return () => {
      unlistenShown?.();
      unlistenWillHide?.();
      unlistenHidden?.();
      unlistenIndex?.();
    };
  }, [reset]);

  const hideAfterAnimation = useCallback(() => {
    setOpen(false);
    window.setTimeout(() => {
      void invoke("hide_launcher").catch(console.error);
    }, 150);
  }, []);

  const copyAnswer = useCallback(async (value: number) => {
    try {
      await invoke("copy_text", { text: formatNumber(value) });
      setCopied(true);
      setStatus("Скопировано");
      window.setTimeout(() => {
        setCopied(false);
        setStatus("");
      }, 850);
    } catch (error) {
      console.error("Clipboard write failed", error);
      setStatus("Не удалось скопировать");
    }
  }, []);

  const runItem = useCallback(async (item: UiResult | undefined) => {
    if (!item) return;
    if (item.kind === "calculator" && item.value !== undefined) {
      await copyAnswer(item.value);
      return;
    }
    if (item.kind === "app") {
      setOpen(false);
      window.setTimeout(() => {
        void invoke("launch_app", { id: item.id }).catch((error: unknown) => {
          console.error("App launch failed", error);
          setStatus("Не удалось запустить приложение");
        });
      }, 145);
      return;
    }
    if (item.kind === "command" && item.command) {
      if (item.command === "reload") {
        setStatus("Обновление индекса…");
        try {
          const count = await invoke<number>("rebuild_index");
          setStatus(`Индекс обновлён · ${count} приложений`);
          setQuery("");
        } catch (error) {
          setStatus(`Ошибка индексации: ${String(error)}`);
        }
      } else {
        await invoke("quit_app");
      }
    }
  }, [copyAnswer]);

  const onKeyDown = useCallback((event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      hideAfterAnimation();
      return;
    }
    if (event.key === "ArrowDown") {
      event.preventDefault();
      move(1);
      return;
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      move(-1);
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      void runItem(items[selectedIndex]);
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "c" && calcValue !== null) {
      event.preventDefault();
      void copyAnswer(calcValue);
    }
  }, [calcValue, copyAnswer, hideAfterAnimation, items, move, runItem, selectedIndex]);

  return (
    <div className="app-shell">
      <AnimatePresence>
        {open && (
          <motion.main
            className="spotwin-panel"
            layout
            initial={{ opacity: 0, scale: 0.975, y: -7 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.985, y: -3 }}
            transition={{ duration: 0.145, ease: [0.16, 1, 0.3, 1] }}
          >
            <SearchBar
              ref={inputRef}
              value={query}
              onChange={(value) => { setQuery(value); setStatus(""); }}
              onKeyDown={onKeyDown}
            />
            <div className="panel-divider" />
            <ResultsList
              items={items}
              selectedIndex={Math.min(selectedIndex, Math.max(0, items.length - 1))}
              onSelect={(item) => void runItem(item)}
              onHover={select}
            />
            <div className="panel-footer">
              <div className="footer-status">
                {copied ? <Check size={13} /> : <Sparkles size={13} />}
                <span>{status || (query.trim().startsWith(">") ? "Команды SpotWin" : "Поиск по Start Menu · Калькулятор")}</span>
              </div>
              <div className="footer-keys"><kbd>↑</kbd><kbd>↓</kbd><span>выбрать</span><kbd>↵</kbd><span>открыть</span><kbd>esc</kbd><span>закрыть</span></div>
            </div>
          </motion.main>
        )}
      </AnimatePresence>
    </div>
  );
}
