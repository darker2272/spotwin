import { forwardRef, type KeyboardEvent } from "react";
import { Search, Command } from "lucide-react";

interface SearchBarProps {
  value: string;
  onChange: (value: string) => void;
  onKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
}

const SearchBar = forwardRef<HTMLInputElement, SearchBarProps>(function SearchBar(
  { value, onChange, onKeyDown },
  ref,
) {
  return (
    <div className="search-row">
      <Search className="search-icon" size={21} strokeWidth={2} />
      <input
        ref={ref}
        autoComplete="off"
        autoCorrect="off"
        spellCheck={false}
        aria-label="Поиск приложений и вычислений"
        placeholder="Найти приложение или вычислить…"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={onKeyDown}
      />
      <div className="shortcut-hint"><Command size={12} /> <span>SpotWin</span></div>
    </div>
  );
});

export default SearchBar;
