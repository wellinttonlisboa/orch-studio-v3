/** A name, with the part that the person wrote marked. */
export function FoundWords({ text, words }: { text: string; words: string }) {
  const wanted = words.trim();
  const at = text.toLowerCase().indexOf(wanted.toLowerCase());
  if (!wanted || at < 0) {
    return text;
  }
  const end = at + wanted.length;
  return (
    <>
      {text.slice(0, at)}
      <mark className="rounded-[3px] bg-accent-brand/35 text-inherit">{text.slice(at, end)}</mark>
      {text.slice(end)}
    </>
  );
}
