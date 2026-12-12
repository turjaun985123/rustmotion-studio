// Command registry + fuzzy matching for the Ctrl/Cmd+K palette.
// A command is data (id/title/keywords/shortcut) plus a run
// callback receiving the app context, so the palette, menus and
// keyboard shortcuts all dispatch the same actions.

export interface CommandDef<Ctx> {
  id: string;
  title: string;
  keywords?: string;
  shortcut?: string;
  run: (ctx: Ctx) => void;
}

/**
 * Subsequence fuzzy score: every query character must appear in
 * order in the text. Higher is better; null means no match.
 * Bonuses: consecutive runs, word starts, exact prefix.
 */
export function fuzzyScore(query: string, text: string): number | null {
  const q = query.trim().toLowerCase();
  if (q.length === 0) return 0;
  const t = text.toLowerCase();
  let score = 0;
  let ti = 0;
  let prevMatched = false;
  for (const ch of q) {
    if (ch === " ") {
      prevMatched = false;
      continue;
    }
    let found = -1;
    for (let i = ti; i < t.length; i += 1) {
      if (t[i] === ch) {
        found = i;
        break;
      }
    }
    if (found < 0) return null;
    score += 1;
    if (prevMatched && found === ti) score += 3; // consecutive run
    if (found === 0 || t[found - 1] === " " || t[found - 1] === "-") score += 2;
    ti = found + 1;
    prevMatched = true;
  }
  if (t.startsWith(q)) score += 5;
  // Prefer shorter targets when scores tie-ish.
  score -= t.length * 0.01;
  return score;
}

export function filterCommands<Ctx>(
  commands: CommandDef<Ctx>[],
  query: string,
): CommandDef<Ctx>[] {
  if (query.trim().length === 0) return commands;
  return commands
    .map((command) => ({
      command,
      score: Math.max(
        fuzzyScore(query, command.title) ?? -Infinity,
        fuzzyScore(query, `${command.title} ${command.keywords ?? ""}`) ?? -Infinity,
      ),
    }))
    .filter((entry) => entry.score > -Infinity)
    .sort((a, b) => b.score - a.score)
    .map((entry) => entry.command);
}
