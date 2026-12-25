type Token = number | "+" | "-" | "*" | "/" | "%" | "(" | ")";

class Parser {
  private index = 0;

  constructor(private readonly tokens: Token[]) {}

  parse(): number {
    const value = this.expression();
    if (this.index !== this.tokens.length) throw new Error("Лишний символ");
    if (!Number.isFinite(value)) throw new Error("Некорректный результат");
    return value;
  }

  private expression(): number {
    let value = this.term();
    while (this.peek() === "+" || this.peek() === "-") {
      const op = this.take();
      const right = this.term();
      value = op === "+" ? value + right : value - right;
    }
    return value;
  }

  private term(): number {
    let value = this.unary();
    while (this.peek() === "*" || this.peek() === "/") {
      const op = this.take();
      const right = this.unary();
      if (op === "/" && right === 0) throw new Error("Деление на ноль");
      value = op === "*" ? value * right : value / right;
    }
    return value;
  }

  private unary(): number {
    if (this.peek() === "+") {
      this.take();
      return this.unary();
    }
    if (this.peek() === "-") {
      this.take();
      return -this.unary();
    }
    return this.postfix();
  }

  private postfix(): number {
    let value = this.primary();
    while (this.peek() === "%") {
      this.take();
      value /= 100;
    }
    return value;
  }

  private primary(): number {
    const token = this.take();
    if (typeof token === "number") return token;
    if (token === "(") {
      const value = this.expression();
      if (this.take() !== ")") throw new Error("Не закрыта скобка");
      return value;
    }
    throw new Error("Ожидалось число");
  }

  private peek(): Token | undefined {
    return this.tokens[this.index];
  }

  private take(): Token {
    const token = this.tokens[this.index];
    if (token === undefined) throw new Error("Неожиданный конец выражения");
    this.index += 1;
    return token;
  }
}

function tokenize(expression: string): Token[] {
  const normalized = expression.replace(/\s+/g, "").replace(/,/g, ".");
  const tokens: Token[] = [];
  let i = 0;

  while (i < normalized.length) {
    const char = normalized[i];
    if (char === undefined) break;
    if (/[0-9.]/.test(char)) {
      const match = normalized.slice(i).match(/^(?:\d+\.?\d*|\.\d+)/);
      if (!match) throw new Error("Некорректное число");
      const value = Number(match[0]);
      if (!Number.isFinite(value)) throw new Error("Некорректное число");
      tokens.push(value);
      i += match[0].length;
      continue;
    }
    if (["+", "-", "*", "/", "%", "(", ")"].includes(char)) {
      tokens.push(char as Token);
      i += 1;
      continue;
    }
    throw new Error("Неизвестный символ");
  }

  if (tokens.length === 0) throw new Error("Пустое выражение");
  return tokens;
}

export function evaluateExpression(expression: string): number | null {
  // Avoid treating ordinary words and filenames as calculator expressions.
  if (!/[+\-*/()%]/.test(expression) && !/^\s*-?\d+(?:[.,]\d+)?\s*$/.test(expression)) {
    return null;
  }
  try {
    const value = new Parser(tokenize(expression)).parse();
    return Number.isFinite(value) ? value : null;
  } catch {
    return null;
  }
}

export function formatNumber(value: number): string {
  return new Intl.NumberFormat(undefined, {
    maximumFractionDigits: 8,
    useGrouping: false,
  }).format(value);
}
