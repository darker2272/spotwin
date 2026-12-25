export type ResultKind = "app" | "calculator" | "command";

export interface SearchHit {
  id: string;
  title: string;
  subtitle: string;
}

export interface UiResult {
  id: string;
  kind: ResultKind;
  title: string;
  subtitle: string;
  value?: number;
  command?: "reload" | "quit";
}
