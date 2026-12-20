import { useState, type ReactNode } from "react";
import ReactMarkdown from "react-markdown";

type Props = {
  content: string;
  className?: string;
};

function CodeBlock({
  children,
  className,
}: {
  children?: ReactNode;
  className?: string;
}) {
  const text = String(children ?? "").replace(/\n$/, "");
  const [copied, setCopied] = useState(false);
  const lang = className?.replace("language-", "") ?? "";

  async function onCopy() {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1200);
    } catch {
      /* ignore */
    }
  }

  return (
    <div className="md-code">
      <div className="md-code-bar">
        <span>{lang || "code"}</span>
        <button type="button" onClick={() => void onCopy()}>
          {copied ? "Copied" : "Copy"}
        </button>
      </div>
      <pre>
        <code className={className}>{text}</code>
      </pre>
    </div>
  );
}

/** Safe Markdown render (no raw HTML). Code blocks include Copy. */
export function MarkdownView({ content, className }: Props) {
  return (
    <div className={className ? `md-body ${className}` : "md-body"}>
      <ReactMarkdown
        components={{
          code({ className: cn, children, ...props }) {
            const isBlock = Boolean(cn) || String(children).includes("\n");
            if (isBlock) {
              return <CodeBlock className={cn}>{children}</CodeBlock>;
            }
            return (
              <code className="md-inline-code" {...props}>
                {children}
              </code>
            );
          },
          pre({ children }) {
            return <>{children}</>;
          },
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
}
