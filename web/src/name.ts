/** The name of the app, written in this one place. */
export const APP_NAME = 'Every Board';
/**
 * Where players send reports of problems. It is written backwards and in parts, so that programs
 * that gather addresses do not find it in the site's files.
 */
const REPORTS_TO = ['gro', 'kuze', 'klub'] as const;

export function reportsTo(): string {
  const [end, place, name] = REPORTS_TO.map((part) => Array.from(part).reverse().join(''));
  return `${name}@${place}.${end}`;
}
