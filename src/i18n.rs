//! All user-facing strings, in es/en/pt. Templates use `{v}`, `{name}`, `{model}`, `{detail}`
//! placeholders filled by the caller with `str::replace`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
    Pt,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Es, Lang::En, Lang::Pt];

    pub fn name(self) -> &'static str {
        match self {
            Lang::Es => "Español",
            Lang::En => "English",
            Lang::Pt => "Português",
        }
    }

    pub fn from_locale(s: &str) -> Lang {
        let s = s.to_ascii_lowercase();
        if s.starts_with("en") {
            Lang::En
        } else if s.starts_with("pt") {
            Lang::Pt
        } else {
            Lang::Es
        }
    }

    pub fn from_env() -> Lang {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty())
            .map_or(Lang::Es, |v| Lang::from_locale(&v))
    }
}

/// One row per key: the compiler enforces exactly three translations (es, en, pt).
macro_rules! strings {
    ($($key:ident => [$es:expr, $en:expr, $pt:expr],)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Key { $($key),* }

        impl Key {
            #[cfg(test)]
            pub const ALL: &'static [Key] = &[$(Key::$key),*];
        }

        pub fn t(lang: Lang, key: Key) -> &'static str {
            let [es, en, pt] = match key { $(Key::$key => [$es, $en, $pt]),* };
            match lang {
                Lang::Es => es,
                Lang::En => en,
                Lang::Pt => pt,
            }
        }
    };
}

strings! {
    WindowTitle => ["Modo desarrollador iOS", "iOS Developer Mode", "Modo de Desenvolvedor iOS"],
    MadeBy => ["Hecho por danieldussan", "Made by danieldussan", "Feito por danieldussan"],
    Language => ["Idioma", "Language", "Idioma"],

    BtnVerify => ["Verificar", "Check", "Verificar"],
    BtnRetry => ["Reintentar", "Retry", "Tentar novamente"],
    BtnActivate => ["Activar", "Activate", "Ativar"],
    BtnWorking => ["Trabajando…", "Working…", "Trabalhando…"],
    BtnVerifyNow => [
        "Ya confirmé / Verificar ahora",
        "I confirmed / Check now",
        "Já confirmei / Verificar agora"
    ],
    Cancel => ["Cancelar", "Cancel", "Cancelar"],
    Details => ["Detalles", "Details", "Detalhes"],

    StageSettings => ["Ajustes", "Settings", "Ajustes"],
    StageRestart => ["Reinicio", "Restart", "Reinício"],
    StageUnlock => ["Desbloqueo", "Unlock", "Desbloqueio"],
    StageConfirm => ["Confirmar", "Confirm", "Confirmar"],
    WrittenSteps => ["Ver pasos escritos", "Show written steps", "Ver passos escritos"],
    CapPlug => ["Conecta el cable", "Plug in the cable", "Conecte o cabo"],
    CapPasscode => ["Desbloquea con tu código", "Unlock with your passcode", "Desbloqueie com seu código"],
    CapTrust => ["Toca Confiar", "Tap Trust", "Toque em Confiar"],
    CapOpenSettings => ["Abre Ajustes", "Open Settings", "Abra Ajustes"],
    CapPrivacy => ["Privacidad y seguridad", "Privacy & Security", "Privacidade e Segurança"],
    CapDevMode => ["Baja hasta Modo de desarrollador", "Scroll down to Developer Mode", "Role até Modo de Desenvolvedor"],
    CapSwitchOn => ["Activa el interruptor", "Turn the switch on", "Ative o botão"],
    CapRestart => ["Toca Reiniciar", "Tap Restart", "Toque em Reiniciar"],
    CapWait => ["Espera, no desconectes", "Wait, keep it plugged in", "Aguarde, não desconecte"],
    CapTurnOn => ["Toca Activar", "Tap Turn On", "Toque em Ativar"],
    CapDone => ["¡Listo!", "Done!", "Pronto!"],
    IosSettings => ["Ajustes", "Settings", "Ajustes"],
    IosPrivacy => ["Privacidad y seguridad", "Privacy & Security", "Privacidade e Segurança"],
    IosDevMode => ["Modo de desarrollador", "Developer Mode", "Modo de Desenvolvedor"],
    IosTrustTitle => ["¿Confiar?", "Trust?", "Confiar?"],
    IosTrust => ["Confiar", "Trust", "Confiar"],
    IosDontTrust => ["No confiar", "Don't Trust", "Não confiar"],
    IosCancel => ["Cancelar", "Cancel", "Cancelar"],
    IosRestart => ["Reiniciar", "Restart", "Reiniciar"],
    IosTurnOn => ["Activar", "Turn On", "Ativar"],

    TitleIdle => ["Listo para verificar", "Ready to check", "Pronto para verificar"],
    BodyIdle => [
        "Conecta tu iPhone por USB y toca Verificar.",
        "Connect your iPhone via USB and tap Check.",
        "Conecte seu iPhone por USB e toque em Verificar."
    ],
    TitleNoUsbmuxd => [
        "Sin conexión con el iPhone",
        "No connection to the iPhone",
        "Sem conexão com o iPhone"
    ],
    BodyNoUsbmuxd => [
        "Conecta el cable y desbloquea el iPhone con tu código (tras un reinicio no responde hasta entonces). Si sigue igual, instala iTunes o Apple Devices desde la web de Apple. Se reintenta solo.",
        "Plug in the cable and unlock the iPhone with your passcode (after a restart it does not respond until then). If nothing changes, install iTunes or Apple Devices from Apple's website. It retries on its own.",
        "Conecte o cabo e desbloqueie o iPhone com seu código (após reiniciar, ele não responde até então). Se continuar igual, instale o iTunes ou o Apple Devices pelo site da Apple. Tenta novamente sozinho."
    ],
    TitleAppleMissing => [
        "Falta iTunes o Apple Devices",
        "iTunes or Apple Devices is missing",
        "Falta o iTunes ou o Apple Devices"
    ],
    BodyAppleMissing => [
        "Windows necesita los controladores de Apple para ver el iPhone. Instala Apple Devices (Microsoft Store) o iTunes; si uno no te funciona, prueba el otro. Reinicia el PC y toca Reintentar.",
        "Windows needs Apple's drivers to see the iPhone. Install Apple Devices (Microsoft Store) or iTunes; if one does not work, try the other. Restart the PC and tap Retry.",
        "O Windows precisa dos drivers da Apple para ver o iPhone. Instale o Apple Devices (Microsoft Store) ou o iTunes; se um não funcionar, tente o outro. Reinicie o PC e toque em Tentar novamente."
    ],
    TitleAppleStopped => [
        "Servicio de Apple detenido",
        "Apple service is not running",
        "Serviço da Apple parado"
    ],
    BodyAppleStopped => [
        "Apple Devices o iTunes está instalado, pero su servicio «Apple Mobile Device Service» no está activo. Reinicia el PC o abre Servicios (services.msc), inicia ese servicio y toca Reintentar.",
        "Apple Devices or iTunes is installed, but its \"Apple Mobile Device Service\" is not running. Restart the PC or open Services (services.msc), start that service and tap Retry.",
        "O Apple Devices ou o iTunes está instalado, mas o serviço \"Apple Mobile Device Service\" não está ativo. Reinicie o PC ou abra Serviços (services.msc), inicie esse serviço e toque em Tentar novamente."
    ],
    PopupDevices => [
        "Apple Devices (recomendado)",
        "Apple Devices (recommended)",
        "Apple Devices (recomendado)"
    ],
    PopupItunes => ["iTunes", "iTunes", "iTunes"],
    PopupClose => ["Cerrar", "Close", "Fechar"],
    TitleNoDevice => ["No hay iPhone", "No iPhone found", "Nenhum iPhone"],
    BodyNoDevice => [
        "Conecta tu iPhone por USB, desbloquéalo y toca Confiar. Se detecta solo.",
        "Connect your iPhone via USB, unlock it and tap Trust. It is detected on its own.",
        "Conecte seu iPhone por USB, desbloqueie-o e toque em Confiar. É detectado sozinho."
    ],
    TitleNotTrusted => ["iPhone sin confianza", "iPhone not trusted", "iPhone não confiável"],
    BodyNotTrusted => [
        "Toca Confiar en el iPhone. Esta pantalla sigue sola.",
        "Tap Trust on the iPhone. This screen continues on its own.",
        "Toque em Confiar no iPhone. Esta tela continua sozinha."
    ],
    TitleNotNeeded => ["No es necesario", "Not needed", "Não é necessário"],
    BodyNotNeeded => [
        "Este iPhone (iOS {v}) no necesita modo desarrollador",
        "This iPhone (iOS {v}) does not need Developer Mode",
        "Este iPhone (iOS {v}) não precisa do modo de desenvolvedor"
    ],
    TitleReady => ["iPhone detectado", "iPhone detected", "iPhone detectado"],
    BodyReady => [
        "{name} · {model} · iOS {v}\nEl modo desarrollador está desactivado.\nToca Activar y sigue los dibujos.",
        "{name} · {model} · iOS {v}\nDeveloper Mode is off.\nTap Activate and follow the drawings.",
        "{name} · {model} · iOS {v}\nO modo de desenvolvedor está desativado.\nToque em Ativar e siga os desenhos."
    ],
    TitleWorking => ["Trabajando…", "Working…", "Trabalhando…"],
    BodyDontUnplug => [
        "No desconectes el cable.",
        "Do not unplug the cable.",
        "Não desconecte o cabo."
    ],
    TitleSettings => [
        "Actívalo en Ajustes",
        "Turn it on in Settings",
        "Ative em Ajustes"
    ],
    BodySettings => [
        "Hazlo en el iPhone, sin desconectar el cable:\n1. Abre Ajustes.\n2. Entra en Privacidad y seguridad y baja hasta el final.\n3. Toca Modo de desarrollador y actívalo.\n4. Toca Reiniciar cuando el iPhone te lo pida.",
        "Do this on the iPhone, without unplugging the cable:\n1. Open Settings.\n2. Go to Privacy & Security and scroll to the bottom.\n3. Tap Developer Mode and turn it on.\n4. Tap Restart when the iPhone asks.",
        "Faça no iPhone, sem desconectar o cabo:\n1. Abra Ajustes.\n2. Entre em Privacidade e Segurança e role até o final.\n3. Toque em Modo de Desenvolvedor e ative-o.\n4. Toque em Reiniciar quando o iPhone pedir."
    ],
    TitleNoToggle => [
        "La opción aún no aparece",
        "The option is not showing yet",
        "A opção ainda não aparece"
    ],
    BodyNoToggle => [
        "La app no pudo mostrar el interruptor en tu iPhone (suele pasar con iOS 16 y 17).\n1. Mira en Ajustes > Privacidad y seguridad, al final de la pantalla.\n2. Si aparece Modo de desarrollador, actívalo y reinicia.\n3. Si no aparece, conecta el iPhone una vez a Xcode en un Mac (en ese Mac aparece). Sin Mac, esta app no puede mostrarlo en tu versión de iOS.\nNo uses «Verificar»: esta pantalla avanza sola cuando el iPhone se reinicia.",
        "The app could not reveal the switch on your iPhone (common on iOS 16 and 17).\n1. Look in Settings > Privacy & Security, at the bottom of the screen.\n2. If Developer Mode is there, turn it on and restart.\n3. If not, connect the iPhone once to Xcode on a Mac (it appears there). Without a Mac, this app cannot reveal it on your iOS version.\nThis screen moves on by itself when the iPhone restarts.",
        "O app não conseguiu mostrar o interruptor no seu iPhone (comum no iOS 16 e 17).\n1. Veja em Ajustes > Privacidade e Segurança, no fim da tela.\n2. Se Modo de Desenvolvedor aparecer, ative-o e reinicie.\n3. Se não, conecte o iPhone uma vez ao Xcode em um Mac (ele aparece lá). Sem Mac, este app não consegue mostrá-lo na sua versão do iOS.\nEsta tela avança sozinha quando o iPhone reiniciar."
    ],
    TitleRebooting => ["Reiniciando...", "Restarting...", "Reiniciando..."],
    BodyRebooting => [
        "Espera a que el iPhone vuelva a encender. No hagas nada más: la conexión regresa sola.",
        "Wait for the iPhone to turn back on. Do nothing else: the connection returns on its own.",
        "Aguarde o iPhone ligar novamente. Não faça mais nada: a conexão volta sozinha."
    ],
    TitleLocked => [
        "Desbloquea el iPhone",
        "Unlock the iPhone",
        "Desbloqueie o iPhone"
    ],
    BodyLocked => [
        "Después de reiniciar, el iPhone necesita tu código. Ingrésalo en el iPhone y esta pantalla seguirá sola.",
        "After restarting, the iPhone needs your passcode. Enter it on the iPhone and this screen will continue on its own.",
        "Após reiniciar, o iPhone precisa do seu código. Digite-o no iPhone e esta tela continuará sozinha."
    ],
    BodyPhoneLocked => [
        "Ingresa tu código en el iPhone. Esta pantalla sigue sola.",
        "Enter your passcode on the iPhone. This screen continues on its own.",
        "Digite seu código no iPhone. Esta tela continua sozinha."
    ],
    TitleConfirm => [
        "Falta tu confirmación",
        "Your confirmation is needed",
        "Falta sua confirmação"
    ],
    BodyConfirm => [
        "En el iPhone aparece «¿Activar Modo de desarrollador?».\n1. Toca Activar.\n2. Ingresa tu código.\nSi no ves el aviso, ve a Ajustes > Privacidad y seguridad > Modo de desarrollador.",
        "The iPhone shows \"Turn On Developer Mode?\".\n1. Tap Turn On.\n2. Enter your passcode.\nIf you do not see it, go to Settings > Privacy & Security > Developer Mode.",
        "O iPhone mostra \"Ativar Modo de Desenvolvedor?\".\n1. Toque em Ativar.\n2. Digite seu código.\nSe não vir o aviso, vá em Ajustes > Privacidade e Segurança > Modo de Desenvolvedor."
    ],
    TitleSuccess => [
        "Modo desarrollador activo",
        "Developer Mode is on",
        "Modo de desenvolvedor ativo"
    ],
    BodySuccess => ["Todo listo.", "All set.", "Tudo pronto."],

    ErrTitle => ["Algo salió mal", "Something went wrong", "Algo deu errado"],
    ErrLocked => [
        "Desbloquea el iPhone y toca Reintentar.",
        "Unlock the iPhone and tap Retry.",
        "Desbloqueie o iPhone e toque em Tentar novamente."
    ],
    ErrReadFailed => [
        "No se pudo leer el iPhone ({detail}).",
        "Could not read the iPhone ({detail}).",
        "Não foi possível ler o iPhone ({detail})."
    ],
    ManualHelp => [
        "Abre Ajustes > Privacidad y seguridad > Modo de desarrollador, actívalo y toca Reiniciar cuando el iPhone te lo pida. Luego toca Reintentar.",
        "Open Settings > Privacy & Security > Developer Mode, turn it on and tap Restart when the iPhone asks. Then tap Retry.",
        "Abra Ajustes > Privacidade e Segurança > Modo de Desenvolvedor, ative-o e toque em Reiniciar quando o iPhone pedir. Depois toque em Tentar novamente."
    ],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_translated() {
        for &k in Key::ALL {
            for l in Lang::ALL {
                assert!(!t(l, k).is_empty(), "{k:?} empty in {l:?}");
            }
        }
    }

    #[test]
    fn locale_parsing() {
        for (s, l) in [
            ("en_US.UTF-8", Lang::En),
            ("pt_BR", Lang::Pt),
            ("es_CO", Lang::Es),
            ("", Lang::Es),
            ("C", Lang::Es),
            ("EN_gb", Lang::En),
        ] {
            assert_eq!(Lang::from_locale(s), l, "{s}");
        }
    }
}
