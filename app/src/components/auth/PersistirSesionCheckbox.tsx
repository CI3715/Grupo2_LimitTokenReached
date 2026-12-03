import "./auth.css";

type Props = {
  id: string;
  checked: boolean;
  disabled: boolean;
  error: string;
  onChange: (valor: boolean) => void;
};

export function PersistirSesionCheckbox({
  id,
  checked,
  disabled,
  error,
  onChange,
}: Props) {
  return (
    <>
      <label className="remember-session" htmlFor={id}>
        <input
          id={id}
          type="checkbox"
          checked={checked}
          disabled={disabled}
          onChange={(event) => onChange(event.target.checked)}
        />
        <span>Mantener sesión iniciada en este dispositivo</span>
      </label>
      {error && (
        <p className="form-error" role="alert">
          {error}
        </p>
      )}
    </>
  );
}
