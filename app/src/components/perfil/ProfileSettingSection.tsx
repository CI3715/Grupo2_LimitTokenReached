import { PersistirSesionCheckbox } from "@/components/auth/PersistirSesionCheckbox"

interface ProfileSettingSectionProps{
    persistirSesion: boolean; 
    cargandoPreferencia: boolean;  
    guardandoPreferencia: boolean;
    errorPreferencia: string; 
    cambiarPersistirSesion: (valor: boolean) => Promise<void>
}

export function ProfileSettingSection(
    {
        persistirSesion,
        cargandoPreferencia, 
        guardandoPreferencia, 
        errorPreferencia, 
        cambiarPersistirSesion
    }: ProfileSettingSectionProps){
    return (
        <section
          className="profile-session-setting profile-card"
          aria-labelledby="profile-session-setting-title"
        >
          <h2 id="profile-session-setting-title">
            Preferencias de sesión
          </h2>
          <PersistirSesionCheckbox
            id="profile-persist-session"
            checked={persistirSesion}
            disabled={
              cargandoPreferencia || guardandoPreferencia
            }
            error={errorPreferencia}
            onChange={(valor) =>
              void cambiarPersistirSesion(valor)
            }
          />
        </section>
        
    )
}