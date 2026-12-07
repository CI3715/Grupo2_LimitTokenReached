import type { ReactNode } from "react";

interface ButtonProps {
  type?: "button" | "submit";
  className?: string;
  pressed?:boolean;
  disabled?: boolean;
  onClick?: () => void;
  children?: ReactNode;
  title?: string | undefined
}

export function Button({
  type = "button",
  className = "account-secondary",
  disabled = false,
  onClick,
  pressed,
  children,
  title
}: ButtonProps) {
  return (
    <button
      type={type}
      className={className}
      disabled={disabled}
      aria-pressed={pressed}
      onClick={onClick}
      title={title}
    >
      {children}
    </button>
  );
}


