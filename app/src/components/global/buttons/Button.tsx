import type { ReactNode } from "react";

interface ButtonProps {
  type?: "button" | "submit";
  className?: string;
  disabled: boolean;
  onClick?: () => void;
  children: ReactNode;
  title?: string | undefined
}

export function Button({
  type = "button",
  className = "account-secondary",
  disabled,
  onClick,
  children,
  title
}: ButtonProps) {
  return (
    <button
      type={type}
      className={className}
      disabled={disabled}
      onClick={onClick}
      title={title}
    >
      {children}
    </button>
  );
}


