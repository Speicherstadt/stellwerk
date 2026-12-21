import { ChevronDown } from "lucide-react";
import { type ComponentProps, type ReactNode, useId } from "react";
import { cn } from "../../lib/utils";

export function Input({ className, ...props }: ComponentProps<"input">) {
  return (
    <input
      className={cn(
        "h-9 w-full min-w-0 rounded-md border border-border-strong bg-background px-3 text-sm placeholder:text-muted-foreground disabled:bg-subtle disabled:text-muted-foreground",
        className,
      )}
      {...props}
    />
  );
}

/** Our own chevron instead of the browser's: it sits at the same inset as the text, in every browser.
    `className` sizes the wrapper, so the control can grow in a flex row. */
export function Select({ className, ...props }: ComponentProps<"select">) {
  return (
    <div className={cn("relative w-full", className)}>
      <select
        className="h-9 w-full appearance-none rounded-md border border-border-strong bg-background pr-8 pl-3 text-sm disabled:bg-subtle disabled:text-muted-foreground"
        {...props}
      />
      <ChevronDown
        className="pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2 text-muted-foreground"
        aria-hidden="true"
      />
    </div>
  );
}

/** A label above its control, linked by id. */
export function Field({ label, children }: { label: string; children: (id: string) => ReactNode }) {
  const id = useId();
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="text-sm font-medium">
        {label}
      </label>
      {children(id)}
    </div>
  );
}
