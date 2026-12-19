type Props<T extends string> = {
  name: string;
  label: string;
  options: [T, string][];
  value: T;
  /** The options are languages, each written in itself. */
  languages?: boolean;
  onPick: (value: T) => void;
};

export function Picker<T extends string>({ name, label, options, value, languages, onPick }: Props<T>) {
  return (
    <div class="picker" role="radiogroup" aria-label={label}>
      <span class="name">{label}</span>
      <span class="choices">
        {options.map(([id, text]) => (
          <label key={id} class={`choice${id === value ? ' picked' : ''}`} lang={languages ? id : undefined}>
            <input type="radio" name={name} checked={id === value} onChange={() => onPick(id)} />
            {text}
          </label>
        ))}
      </span>
    </div>
  );
}
