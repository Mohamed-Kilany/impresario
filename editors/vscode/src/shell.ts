// Shell quoting for commands typed into the integrated terminal.
//
// `terminal.sendText` sends the command to whichever shell profile the user
// configured, so the quoting has to follow the host platform: Windows
// terminals are cmd.exe/PowerShell by default, everywhere else is POSIX.

/**
 * Quote one argument for cmd.exe or PowerShell.
 *
 * Both shells treat backslashes literally inside double quotes (so Windows
 * paths keep their separators) and a doubled double quote as one literal
 * quote.
 */
export function windowsQuote(value: string): string {
  return `"${value.replace(/"/g, '""')}"`;
}

/**
 * Quote one argument for a POSIX shell.
 *
 * Everything inside single quotes is literal. An embedded single quote is
 * written by closing the quote, escaping the quote and reopening it.
 */
export function posixQuote(value: string): string {
  return `'${value.replace(/'/g, "'\\''")}'`;
}

/** Quote one argument for the terminal shell on this host. */
export function shellQuote(value: string): string {
  return process.platform === "win32" ? windowsQuote(value) : posixQuote(value);
}
