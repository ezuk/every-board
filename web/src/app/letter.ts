/** An email that a player sends with their own program. */

/** What every program for email takes in a link. Some cut off what is longer. */
const LONGEST = 1900;

/** The link that begins an email, and whether the whole text fits into it. */
export function letter(to: string, subject: string, text: string) {
  const link = (body: string) =>
    `mailto:${to}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`;
  const all = link(text.replace(/\r?\n/g, '\r\n'));
  if (all.length <= LONGEST) return { link: all, whole: true };
  return { link: link('The report has been copied. Please paste it here.\r\n\r\n'), whole: false };
}
