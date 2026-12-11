import { Fragment } from 'react';

export function FlagText({ text }: { text: string }) {
  const parts = text.split(/(\s+)/);

  return (
    <>
      {parts.map((part, index) =>
        part.startsWith('--') ? (
          <code className="inline-flag" key={index}>
            {part}
          </code>
        ) : (
          <Fragment key={index}>{part}</Fragment>
        )
      )}
    </>
  );
}
