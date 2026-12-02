//! Mensajes de `tc2 release` (F7-3).

crate::i18n::textos! {
    USO_RELEASE {
        es: "uso: release [--json] vX.Y.Z",
        en: "usage: release [--json] vX.Y.Z",
    }
    VERSION_NO_MAYOR {
        es: "la version {tag} no es mayor que la ultima publicada en main ({ultimo}): pide una mayor",
        en: "version {tag} is not greater than the last one published on main ({ultimo}): ask for a greater one",
    }
    NADA_QUE_PUBLICAR {
        es: "develop no tiene merges nuevos desde {desde}: no hay nada que publicar en {tag}",
        en: "develop has no new merges since {desde}: there is nothing to publish in {tag}",
    }
    REQUIERE_PERSONA {
        es: "develop ya esta en main sin PR abierto: solo una persona pone el tag {tag} sobre ese merge; lanza tc2 release {tag} desde una terminal",
        en: "develop is already in main with no open PR: only a person puts tag {tag} on that merge; run tc2 release {tag} from a terminal",
    }
    MERGE_NO_ENCONTRADO {
        es: "no hay en main un merge cuyo segundo padre sea {padre}: release no pone el tag {tag} sobre la punta a ciegas",
        en: "main has no merge whose second parent is {padre}: release does not put tag {tag} on the tip blindly",
    }
    ESPERANDO_PR {
        es: "PR {pr} de develop a main abierto con las notas de {tag}: relanza tc2 release {tag} cuando sus puertas esten en verde",
        en: "PR {pr} from develop to main open with the notes of {tag}: run tc2 release {tag} again when its gates are green",
    }
}
