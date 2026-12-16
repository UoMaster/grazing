export type PatchLineNumber = {
  old: number | null;
  next: number | null;
};

export function patchLineNumbers(lines: string[]): PatchLineNumber[] {
  let oldNext = 0;
  let newNext = 0;
  let active = false;
  return lines.map((line) => {
    if (line.startsWith('diff --git')) {
      active = false;
      return { old: null, next: null };
    }
    if (line.startsWith('@@')) {
      const match = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(line);
      if (match) {
        oldNext = Number(match[1]);
        newNext = Number(match[2]);
        active = true;
      } else {
        active = false;
      }
      return { old: null, next: null };
    }
    if (!active || line.startsWith('\\')) return { old: null, next: null };
    if (line.startsWith('-')) {
      const value = { old: oldNext, next: null };
      oldNext += 1;
      return value;
    }
    if (line.startsWith('+')) {
      const value = { old: null, next: newNext };
      newNext += 1;
      return value;
    }
    if (line.startsWith(' ')) {
      const value = { old: oldNext, next: newNext };
      oldNext += 1;
      newNext += 1;
      return value;
    }
    return { old: null, next: null };
  });
}
