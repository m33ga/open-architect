// A key binding drawn as key caps, for example Ctrl + K, then Z.

import { formatBinding } from "../commands/keys";

export function Keys({ chords }: { chords: readonly string[] }) {
  const text = formatBinding(chords);
  return (
    <span className="keys">
      <span className="visually-hidden">{text}</span>
      {text.split(" ").map((chord, step) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: the steps of a chord are positional.
        <span key={step} className="keys__chord" aria-hidden="true">
          {chord.split(/\+(?=.)/).map((key) => (
            <kbd key={key}>{key}</kbd>
          ))}
        </span>
      ))}
    </span>
  );
}
