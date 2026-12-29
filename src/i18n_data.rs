use crate::i18n::Lang;

pub fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    match lang {
        Lang::English => en(key),
        Lang::French => fr(key),
        Lang::Spanish => es(key),
        Lang::German => de(key),
        Lang::Chinese => zh(key),
        Lang::Japanese => ja(key),
        Lang::Korean => ko(key),
        Lang::Arabic => ar(key),
        Lang::Hindi => hi(key),
        Lang::Indonesian => id(key),
        Lang::Russian => ru(key),
        Lang::Portuguese => pt(key),
    }
}

fn en(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("Mark paid"),
        "web.mark_unpaid" => Some("Mark unpaid"),
        "web.back" => Some("Back to this month"),
        "month.start_next" => Some("Start next month"),
        "month.start_next_tooltip" => Some("Close {current} and start {next}"),
        "start_next.title" => Some("Start {month}?"),
        "start_next.body" => Some(
            "{current} will be closed and become read-only. Your income lines, repeating bills (all unpaid), savings rate and targets carry over to {month}. One-off bills and recorded purchases stay in {current}.",
        ),
        "start_next.confirm" => Some("Start {month}"),
        "banner.started" => Some("{month} is now open."),
        "settings.appearance" => Some("Appearance"),
        "settings.appearance_help" => Some("Light, Dark, or Auto to follow Windows."),
        "theme.light" => Some("Light"),
        "theme.dark" => Some("Dark"),
        "theme.auto" => Some("Auto"),
        "app.settings" => Some("Settings"),
        "month.jan" => Some("January"),
        "month.feb" => Some("February"),
        "month.mar" => Some("March"),
        "month.apr" => Some("April"),
        "month.may" => Some("May"),
        "month.jun" => Some("June"),
        "month.jul" => Some("July"),
        "month.aug" => Some("August"),
        "month.sep" => Some("September"),
        "month.oct" => Some("October"),
        "month.nov" => Some("November"),
        "month.dec" => Some("December"),
        "month.closed" => Some("Closed"),
        "tooltip.prev_month" => Some("Previous month"),
        "tooltip.next_month" => Some("Next month"),
        "money.title" => Some("MONEY IN"),
        "money.add" => Some("Add income"),
        "money.total" => Some("Total in"),
        "income.label" => Some("Label"),
        "income.other" => Some("Other income"),
        "income.remove" => Some("Remove income line"),
        "money.quick" => Some("Quick add"),
        "bills.title" => Some("BILLS THIS MONTH"),
        "bills.add" => Some("Add bill"),
        "bills.empty_title" => Some("No bills yet."),
        "bills.empty_body" => {
            Some("Add rent, electricity, phone — anything that comes round each month.")
        }
        "bills.left_to_pay" => Some("Left to pay"),
        "bills.total" => Some("Bills total"),
        "bills.paid_helper" => Some(
            "Marking a bill paid only tracks what's left to go out. It doesn't change your free-to-spend.",
        ),
        "bills.share" => Some("{share} of income"),
        "bills.due" => Some("Due {date}"),
        "bills.paid" => Some("Paid"),
        "bills.paid_on" => Some("Paid {date}"),
        "bills.no_due" => Some("No due date"),
        "bills.monthly" => Some("Monthly"),
        "bills.oneoff" => Some("One-off"),
        "tooltip.edit_bill" => Some("Edit bill"),
        "tooltip.delete_bill" => Some("Delete bill"),
        "purchases.title" => Some("RECORDED PURCHASES"),
        "purchases.empty_title" => Some("Nothing recorded yet."),
        "purchases.empty_body" => {
            Some("When you buy something, record it here to keep the free number honest.")
        }
        "purchases.total" => Some("Recorded total"),
        "tooltip.remove_purchase" => Some("Remove purchase"),
        "hero.kicker" => Some("FREE TO SPEND THIS MONTH"),
        "hero.empty_caption" => Some("Enter your income below to see what's free to spend."),
        "hero.caption" => Some("after {bills} in bills and {savings} set aside"),
        "hero.caption_purchases" => Some(", and {purchases} in recorded purchases"),
        "hero.over" => Some("Over by {amount}"),
        "legend.bills" => Some("Bills {pct}"),
        "legend.savings" => Some("Savings {pct}"),
        "legend.purchases" => Some("Purchases {pct}"),
        "legend.free" => Some("Free {pct}"),
        "guide.bills_within" => Some("Bills within {target}% target"),
        "guide.bills_over" => Some("Bills {points} pts over {target}% target"),
        "guide.savings_on" => Some("Savings on {target}% target"),
        "guide.savings_below" => Some("Savings {points} pts below {target}% target"),
        "guide.tooltip" => Some(
            "A starting point, not a rule: keep bills at or under 50% of income and save 20%. Free-to-spend covers food, transport, fun and other purchases. Change the targets in Settings.",
        ),
        "hero.set_aside" => Some("Set aside"),
        "hero.of_income" => Some("of income"),
        "hero.set_aside_readonly" => Some("Set aside {rate}% of income"),
        "tooltip.decrease_rate" => Some("Decrease savings rate"),
        "tooltip.increase_rate" => Some("Increase savings rate"),
        "closed.notice" => Some("This month is closed and read-only."),
        "closed.back" => Some("Back to {month}"),
        "check.kicker" => Some("CAN I PAY THIS?"),
        "check.subtitle" => Some("Test a purchase against what's left this month."),
        "check.what" => Some("What is it? (optional)"),
        "check.hint" => Some("Dishwasher"),
        "check.amount" => Some("Amount"),
        "check.neutral_headline" => Some("Can I pay this?"),
        "check.neutral_prompt" => {
            Some("Type an amount to check it against what's left this month.")
        }
        "check.needs_income_headline" => Some("Add your income first"),
        "check.needs_income_body" => Some("Add this month's income first, then I can tell you."),
        "check.yes_headline" => Some("Yes, you can pay this."),
        "check.yes_body" => Some("After {amount}, you'd still have {remaining} free this month."),
        "check.no_headline" => Some("Not this month."),
        "check.no_body" => {
            Some("You're {shortfall} short. {free} is free and this costs {amount}.")
        }
        "check.over_headline" => Some("Not right now."),
        "check.over_body" => Some(
            "You're already {over} over after bills and savings. This would put you {shortfall} short.",
        ),
        "check.record" => Some("Record purchase"),
        "purchase.default" => Some("Purchase"),
        "settings.title" => Some("Settings"),
        "settings.currency" => Some("Currency symbol"),
        "settings.currency_help" => Some("1–3 characters. Used everywhere amounts are shown."),
        "settings.currency_error" => Some("Use 1–3 characters, e.g. €."),
        "settings.language" => Some("Language"),
        "settings.language_help" => Some(
            "Changes the app's text and quick label suggestions. Names you already typed stay as they are.",
        ),
        "settings.bills_target" => Some("Bills target (% of income)"),
        "settings.savings_target" => Some("Savings target (% of income)"),
        "settings.targets_help" => {
            Some("Targets apply to this month and future months. Past months keep their own.")
        }
        "settings.guide_help" => Some(
            "A starting point, not a rule: bills at or under 50% and savings 20%. Free-to-spend covers food, transport, fun and other purchases.",
        ),
        "settings.targets_error" => {
            Some("Bills and savings targets can't add up to more than 100%.")
        }
        "settings.data_at" => Some("Your data is saved at"),
        "common.cancel" => Some("Cancel"),
        "common.save" => Some("Save changes"),
        "common.delete" => Some("Delete"),
        "common.amount" => Some("Amount"),
        "bill.add_title" => Some("Add bill"),
        "bill.edit_title" => Some("Edit bill"),
        "bill.name" => Some("Name"),
        "bill.name_hint" => Some("e.g. Rent"),
        "bill.due" => Some("Due day (optional)"),
        "bill.due_hint" => Some("e.g. 5"),
        "bill.repeats" => Some("Repeats every month"),
        "bill.repeats_help" => Some(
            "Copied into each new month. Changes apply here and become the default for future months.",
        ),
        "bill.oneoff_help" => Some("Only in this month."),
        "bill.name_error" => Some("Give this bill a name (1–40 characters)."),
        "bill.due_error" => Some("Enter a day from 1 to 31, or leave it blank."),
        "bill.common_bills" => Some("Common bills"),
        "delete.title" => Some("Delete bill?"),
        "delete.repeat_body" => Some(
            "Delete '{name}'? It will be removed from this month and won't appear in future months. Past months keep their copy.",
        ),
        "delete.oneoff_body" => Some("Delete '{name}' from this month?"),
        "banner.rollover" => Some(
            "A new month has started. I've copied your income and recurring bills into {month}.",
        ),
        "banner.recovered" => {
            Some("Your latest save was missing or unreadable, so I restored the previous copy.")
        }
        "banner.save_error" => Some("Couldn't save your latest changes: {error}"),
        "err.amount_empty" => Some("Enter an amount."),
        "err.amount_zero" => Some("Enter an amount above 0."),
        "err.amount_decimals" => Some("Use at most 2 decimals."),
        "err.amount_large" => Some("That amount is too large."),
        "err.amount_invalid" => Some("Use a number like 520 or 520,50."),
        "err.percent_invalid" => Some("Use a whole number from 0 to 100."),
        "err.income_label" => Some("Use 1–40 characters."),
        _ => None,
    }
}

fn fr(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("Marquer payée"),
        "web.mark_unpaid" => Some("Marquer impayée"),
        "web.back" => Some("Retour à ce mois"),
        "month.start_next" => Some("Commencer le mois suivant"),
        "month.start_next_tooltip" => Some("Clôturer {current} et commencer {next}"),
        "start_next.title" => Some("Commencer {month} ?"),
        "start_next.body" => Some(
            "{current} sera clôturé et passera en lecture seule. Vos revenus, factures récurrentes (toutes impayées), taux d'épargne et objectifs sont reportés sur {month}. Les factures ponctuelles et achats enregistrés restent dans {current}.",
        ),
        "start_next.confirm" => Some("Commencer {month}"),
        "banner.started" => Some("{month} est maintenant ouvert."),
        "settings.appearance" => Some("Apparence"),
        "settings.appearance_help" => Some("Clair, Sombre, ou Auto pour suivre Windows."),
        "theme.light" => Some("Clair"),
        "theme.dark" => Some("Sombre"),
        "theme.auto" => Some("Auto"),
        "app.settings" => Some("Paramètres"),
        "month.jan" => Some("janvier"),
        "month.feb" => Some("février"),
        "month.mar" => Some("mars"),
        "month.apr" => Some("avril"),
        "month.may" => Some("mai"),
        "month.jun" => Some("juin"),
        "month.jul" => Some("juillet"),
        "month.aug" => Some("août"),
        "month.sep" => Some("septembre"),
        "month.oct" => Some("octobre"),
        "month.nov" => Some("novembre"),
        "month.dec" => Some("décembre"),
        "month.closed" => Some("Clôturé"),
        "tooltip.prev_month" => Some("Mois précédent"),
        "tooltip.next_month" => Some("Mois suivant"),
        "money.title" => Some("ARGENT ENTRANT"),
        "money.add" => Some("Ajouter un revenu"),
        "money.total" => Some("Total entrant"),
        "income.label" => Some("Libellé"),
        "income.other" => Some("Autre revenu"),
        "income.remove" => Some("Supprimer la ligne de revenu"),
        "money.quick" => Some("Ajout rapide"),
        "bills.title" => Some("FACTURES DU MOIS"),
        "bills.add" => Some("Ajouter une facture"),
        "bills.empty_title" => Some("Aucune facture pour l'instant."),
        "bills.empty_body" => {
            Some("Ajoutez le loyer, l'électricité, le téléphone — tout ce qui revient chaque mois.")
        }
        "bills.left_to_pay" => Some("Reste à payer"),
        "bills.total" => Some("Total des factures"),
        "bills.paid_helper" => Some(
            "Marquer une facture comme payée sert seulement à suivre ce qui reste à sortir. Cela ne change pas votre reste à dépenser.",
        ),
        "bills.share" => Some("{share} des revenus"),
        "bills.due" => Some("Échéance {date}"),
        "bills.paid" => Some("Payée"),
        "bills.paid_on" => Some("Payée le {date}"),
        "bills.no_due" => Some("Pas d'échéance"),
        "bills.monthly" => Some("Mensuelle"),
        "bills.oneoff" => Some("Ponctuelle"),
        "tooltip.edit_bill" => Some("Modifier la facture"),
        "tooltip.delete_bill" => Some("Supprimer la facture"),
        "purchases.title" => Some("ACHATS ENREGISTRÉS"),
        "purchases.empty_title" => Some("Rien d'enregistré pour l'instant."),
        "purchases.empty_body" => Some(
            "Quand vous faites un achat, enregistrez-le ici pour que le reste à dépenser reste juste.",
        ),
        "purchases.total" => Some("Total enregistré"),
        "tooltip.remove_purchase" => Some("Supprimer l'achat"),
        "hero.kicker" => Some("RESTE À DÉPENSER CE MOIS"),
        "hero.empty_caption" => {
            Some("Saisissez vos revenus ci-dessous pour voir ce qui reste à dépenser.")
        }
        "hero.caption" => Some("après {bills} de factures et {savings} mis de côté"),
        "hero.caption_purchases" => Some(", et {purchases} en achats enregistrés"),
        "hero.over" => Some("Dépassement de {amount}"),
        "legend.bills" => Some("Factures {pct}"),
        "legend.savings" => Some("Épargne {pct}"),
        "legend.purchases" => Some("Achats {pct}"),
        "legend.free" => Some("Disponible {pct}"),
        "guide.bills_within" => Some("Factures dans la cible de {target} %"),
        "guide.bills_over" => Some("Factures {points} pts au-dessus de la cible de {target} %"),
        "guide.savings_on" => Some("Épargne à la cible de {target} %"),
        "guide.savings_below" => Some("Épargne {points} pts sous la cible de {target} %"),
        "guide.tooltip" => Some(
            "Un point de départ, pas une règle : gardez les factures à 50 % des revenus ou moins et épargnez 20 %. Le reste à dépenser couvre la nourriture, les transports, les loisirs et les autres achats. Modifiez les cibles dans les paramètres.",
        ),
        "hero.set_aside" => Some("Mettre de côté"),
        "hero.of_income" => Some("des revenus"),
        "hero.set_aside_readonly" => Some("Mettre de côté {rate} % des revenus"),
        "tooltip.decrease_rate" => Some("Diminuer le taux d'épargne"),
        "tooltip.increase_rate" => Some("Augmenter le taux d'épargne"),
        "closed.notice" => Some("Ce mois est clôturé et en lecture seule."),
        "closed.back" => Some("Retour à {month}"),
        "check.kicker" => Some("PUIS-JE PAYER CECI ?"),
        "check.subtitle" => Some("Testez un achat par rapport à ce qui reste ce mois-ci."),
        "check.what" => Some("C'est quoi ? (facultatif)"),
        "check.hint" => Some("Lave-vaisselle"),
        "check.amount" => Some("Montant"),
        "check.neutral_headline" => Some("Puis-je payer ceci ?"),
        "check.neutral_prompt" => {
            Some("Saisissez un montant pour vérifier par rapport à ce qui reste ce mois-ci.")
        }
        "check.needs_income_headline" => Some("Ajoutez d'abord vos revenus"),
        "check.needs_income_body" => {
            Some("Ajoutez d'abord les revenus de ce mois, puis je pourrai vous répondre.")
        }
        "check.yes_headline" => Some("Oui, vous pouvez payer ceci."),
        "check.yes_body" => {
            Some("Après {amount}, il vous resterait {remaining} de disponible ce mois-ci.")
        }
        "check.no_headline" => Some("Pas ce mois-ci."),
        "check.no_body" => {
            Some("Il vous manque {shortfall}. {free} est disponible et cet achat coûte {amount}.")
        }
        "check.over_headline" => Some("Pas pour le moment."),
        "check.over_body" => Some(
            "Vous avez déjà un dépassement de {over} après les factures et l'épargne. Il vous manquerait alors {shortfall}.",
        ),
        "check.record" => Some("Enregistrer l'achat"),
        "purchase.default" => Some("Achat"),
        "settings.title" => Some("Paramètres"),
        "settings.currency" => Some("Symbole de devise"),
        "settings.currency_help" => {
            Some("1 à 3 caractères. Utilisé partout où un montant est affiché.")
        }
        "settings.currency_error" => Some("Utilisez 1 à 3 caractères, p. ex. €."),
        "settings.language" => Some("Langue"),
        "settings.language_help" => Some(
            "Modifie le texte de l'application et les suggestions de libellés rapides. Les noms déjà saisis restent tels quels.",
        ),
        "settings.bills_target" => Some("Objectif factures (% des revenus)"),
        "settings.savings_target" => Some("Objectif épargne (% des revenus)"),
        "settings.targets_help" => Some(
            "Les objectifs s'appliquent à ce mois et aux suivants. Les mois passés gardent les leurs.",
        ),
        "settings.guide_help" => Some(
            "Un point de départ, pas une règle : factures à 50 % ou moins et épargne à 20 %. Le reste à dépenser couvre la nourriture, les transports, les loisirs et les autres achats.",
        ),
        "settings.targets_error" => {
            Some("Les objectifs factures et épargne ne peuvent pas dépasser 100 % au total.")
        }
        "settings.data_at" => Some("Vos données sont enregistrées dans"),
        "common.cancel" => Some("Annuler"),
        "common.save" => Some("Enregistrer les modifications"),
        "common.delete" => Some("Supprimer"),
        "common.amount" => Some("Montant"),
        "bill.add_title" => Some("Ajouter une facture"),
        "bill.edit_title" => Some("Modifier la facture"),
        "bill.name" => Some("Nom"),
        "bill.name_hint" => Some("ex. Loyer"),
        "bill.due" => Some("Jour d'échéance (facultatif)"),
        "bill.due_hint" => Some("ex. 5"),
        "bill.repeats" => Some("Se répète chaque mois"),
        "bill.repeats_help" => Some(
            "Copiée dans chaque nouveau mois. Les modifications s'appliquent ici et deviennent la valeur par défaut pour les mois suivants.",
        ),
        "bill.oneoff_help" => Some("Seulement ce mois-ci."),
        "bill.name_error" => Some("Donnez un nom à cette facture (1 à 40 caractères)."),
        "bill.due_error" => Some("Saisissez un jour de 1 à 31, ou laissez vide."),
        "bill.common_bills" => Some("Factures courantes"),
        "delete.title" => Some("Supprimer la facture ?"),
        "delete.repeat_body" => Some(
            "Supprimer '{name}' ? Elle sera retirée de ce mois et n'apparaîtra pas dans les mois suivants. Les mois passés conservent leur copie.",
        ),
        "delete.oneoff_body" => Some("Supprimer '{name}' de ce mois ?"),
        "banner.rollover" => Some(
            "Un nouveau mois a commencé. J'ai copié vos revenus et factures récurrentes dans {month}.",
        ),
        "banner.recovered" => Some(
            "Votre dernière sauvegarde était absente ou illisible, j'ai donc restauré la copie précédente.",
        ),
        "banner.save_error" => {
            Some("Impossible d'enregistrer vos dernières modifications : {error}")
        }
        "err.amount_empty" => Some("Saisissez un montant."),
        "err.amount_zero" => Some("Saisissez un montant supérieur à 0."),
        "err.amount_decimals" => Some("Utilisez au maximum 2 décimales."),
        "err.amount_large" => Some("Ce montant est trop élevé."),
        "err.amount_invalid" => Some("Utilisez un nombre comme 520 ou 520,50."),
        "err.percent_invalid" => Some("Utilisez un nombre entier de 0 à 100."),
        "err.income_label" => Some("Utilisez 1 à 40 caractères."),
        _ => None,
    }
}

fn es(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("Marcar como pagada"),
        "web.mark_unpaid" => Some("Marcar como no pagada"),
        "web.back" => Some("Volver a este mes"),
        "month.start_next" => Some("Empezar el mes siguiente"),
        "month.start_next_tooltip" => Some("Cerrar {current} y empezar {next}"),
        "start_next.title" => Some("¿Empezar {month}?"),
        "start_next.body" => Some(
            "{current} se cerrará y quedará en solo lectura. Tus ingresos, facturas recurrentes (todas sin pagar), tasa de ahorro y objetivos pasan a {month}. Las facturas puntuales y compras registradas se quedan en {current}.",
        ),
        "start_next.confirm" => Some("Empezar {month}"),
        "banner.started" => Some("{month} ya está abierto."),
        "settings.appearance" => Some("Apariencia"),
        "settings.appearance_help" => Some("Claro, Oscuro o Automático para seguir a Windows."),
        "theme.light" => Some("Claro"),
        "theme.dark" => Some("Oscuro"),
        "theme.auto" => Some("Automático"),
        "app.settings" => Some("Ajustes"),
        "month.jan" => Some("enero"),
        "month.feb" => Some("febrero"),
        "month.mar" => Some("marzo"),
        "month.apr" => Some("abril"),
        "month.may" => Some("mayo"),
        "month.jun" => Some("junio"),
        "month.jul" => Some("julio"),
        "month.aug" => Some("agosto"),
        "month.sep" => Some("septiembre"),
        "month.oct" => Some("octubre"),
        "month.nov" => Some("noviembre"),
        "month.dec" => Some("diciembre"),
        "month.closed" => Some("Cerrado"),
        "tooltip.prev_month" => Some("Mes anterior"),
        "tooltip.next_month" => Some("Mes siguiente"),
        "money.title" => Some("INGRESOS"),
        "money.add" => Some("Añadir ingreso"),
        "money.total" => Some("Total de ingresos"),
        "income.label" => Some("Etiqueta"),
        "income.other" => Some("Otros ingresos"),
        "income.remove" => Some("Quitar línea de ingreso"),
        "money.quick" => Some("Añadir rápido"),
        "bills.title" => Some("FACTURAS DE ESTE MES"),
        "bills.add" => Some("Añadir factura"),
        "bills.empty_title" => Some("Aún no hay facturas."),
        "bills.empty_body" => Some("Añade alquiler, luz, teléfono — todo lo que llega cada mes."),
        "bills.left_to_pay" => Some("Queda por pagar"),
        "bills.total" => Some("Total de facturas"),
        "bills.paid_helper" => Some(
            "Marcar una factura como pagada solo controla lo que queda por salir. No cambia tu dinero libre para gastar.",
        ),
        "bills.share" => Some("{share} de los ingresos"),
        "bills.due" => Some("Vence el {date}"),
        "bills.paid" => Some("Pagada"),
        "bills.paid_on" => Some("Pagada el {date}"),
        "bills.no_due" => Some("Sin fecha de vencimiento"),
        "bills.monthly" => Some("Mensual"),
        "bills.oneoff" => Some("Única"),
        "tooltip.edit_bill" => Some("Editar factura"),
        "tooltip.delete_bill" => Some("Eliminar factura"),
        "purchases.title" => Some("COMPRAS REGISTRADAS"),
        "purchases.empty_title" => Some("Aún no hay nada registrado."),
        "purchases.empty_body" => {
            Some("Cuando compres algo, regístralo aquí para que el dinero libre sea exacto.")
        }
        "purchases.total" => Some("Total registrado"),
        "tooltip.remove_purchase" => Some("Quitar compra"),
        "hero.kicker" => Some("DINERO LIBRE PARA GASTAR ESTE MES"),
        "hero.empty_caption" => {
            Some("Introduce tus ingresos abajo para ver cuánto te queda libre para gastar.")
        }
        "hero.caption" => Some("después de {bills} en facturas y {savings} apartados"),
        "hero.caption_purchases" => Some(", y {purchases} en compras registradas"),
        "hero.over" => Some("Te pasas por {amount}"),
        "legend.bills" => Some("Facturas {pct}"),
        "legend.savings" => Some("Ahorro {pct}"),
        "legend.purchases" => Some("Compras {pct}"),
        "legend.free" => Some("Libre {pct}"),
        "guide.bills_within" => Some("Facturas dentro del objetivo del {target} %"),
        "guide.bills_over" => Some("Facturas {points} pts por encima del objetivo del {target} %"),
        "guide.savings_on" => Some("Ahorro en el objetivo del {target} %"),
        "guide.savings_below" => Some("Ahorro {points} pts por debajo del objetivo del {target} %"),
        "guide.tooltip" => Some(
            "Un punto de partida, no una regla: mantén las facturas en el 50 % de los ingresos o menos y ahorra el 20 %. El dinero libre para gastar cubre comida, transporte, ocio y otras compras. Cambia los objetivos en Ajustes.",
        ),
        "hero.set_aside" => Some("Apartar"),
        "hero.of_income" => Some("de los ingresos"),
        "hero.set_aside_readonly" => Some("Apartar el {rate} % de los ingresos"),
        "tooltip.decrease_rate" => Some("Bajar el porcentaje de ahorro"),
        "tooltip.increase_rate" => Some("Subir el porcentaje de ahorro"),
        "closed.notice" => Some("Este mes está cerrado y solo se puede leer."),
        "closed.back" => Some("Volver a {month}"),
        "check.kicker" => Some("¿PUEDO PAGAR ESTO?"),
        "check.subtitle" => Some("Prueba una compra con lo que queda este mes."),
        "check.what" => Some("¿Qué es? (opcional)"),
        "check.hint" => Some("Lavavajillas"),
        "check.amount" => Some("Importe"),
        "check.neutral_headline" => Some("¿Puedo pagar esto?"),
        "check.neutral_prompt" => {
            Some("Escribe un importe para comprobarlo con lo que queda este mes.")
        }
        "check.needs_income_headline" => Some("Añade primero tus ingresos"),
        "check.needs_income_body" => Some("Añade primero los ingresos de este mes y te diré."),
        "check.yes_headline" => Some("Sí, puedes pagar esto."),
        "check.yes_body" => {
            Some("Después de {amount}, aún te quedarían {remaining} libres este mes.")
        }
        "check.no_headline" => Some("Este mes no."),
        "check.no_body" => Some("Te faltan {shortfall}. Hay {free} libres y esto cuesta {amount}."),
        "check.over_headline" => Some("Ahora no."),
        "check.over_body" => Some(
            "Ya te has pasado por {over} después de facturas y ahorro. Con esto te faltarían {shortfall}.",
        ),
        "check.record" => Some("Registrar compra"),
        "purchase.default" => Some("Compra"),
        "settings.title" => Some("Ajustes"),
        "settings.currency" => Some("Símbolo de moneda"),
        "settings.currency_help" => Some("De 1 a 3 caracteres. Se usa donde se muestran importes."),
        "settings.currency_error" => Some("Usa de 1 a 3 caracteres, p. ej. €."),
        "settings.language" => Some("Idioma"),
        "settings.language_help" => Some(
            "Cambia el texto de la app y las sugerencias rápidas de etiquetas. Los nombres que ya escribiste se quedan igual.",
        ),
        "settings.bills_target" => Some("Objetivo de facturas (% de ingresos)"),
        "settings.savings_target" => Some("Objetivo de ahorro (% de ingresos)"),
        "settings.targets_help" => Some(
            "Los objetivos se aplican a este mes y a los futuros. Los meses pasados conservan los suyos.",
        ),
        "settings.guide_help" => Some(
            "Un punto de partida, no una regla: facturas al 50 % o menos y ahorro del 20 %. El dinero libre para gastar cubre comida, transporte, ocio y otras compras.",
        ),
        "settings.targets_error" => {
            Some("Los objetivos de facturas y ahorro no pueden sumar más del 100 %.")
        }
        "settings.data_at" => Some("Tus datos se guardan en"),
        "common.cancel" => Some("Cancelar"),
        "common.save" => Some("Guardar cambios"),
        "common.delete" => Some("Eliminar"),
        "common.amount" => Some("Importe"),
        "bill.add_title" => Some("Añadir factura"),
        "bill.edit_title" => Some("Editar factura"),
        "bill.name" => Some("Nombre"),
        "bill.name_hint" => Some("p. ej., Alquiler"),
        "bill.due" => Some("Día de vencimiento (opcional)"),
        "bill.due_hint" => Some("p. ej., 5"),
        "bill.repeats" => Some("Se repite cada mes"),
        "bill.repeats_help" => Some(
            "Se copia en cada mes nuevo. Los cambios se aplican aquí y pasan a ser los predeterminados para los meses futuros.",
        ),
        "bill.oneoff_help" => Some("Solo este mes."),
        "bill.name_error" => Some("Ponle un nombre a esta factura (de 1 a 40 caracteres)."),
        "bill.due_error" => Some("Escribe un día del 1 al 31 o déjalo en blanco."),
        "bill.common_bills" => Some("Facturas frecuentes"),
        "delete.title" => Some("¿Eliminar factura?"),
        "delete.repeat_body" => Some(
            "¿Eliminar '{name}'? Se quitará de este mes y no aparecerá en los meses futuros. Los meses pasados conservan su copia.",
        ),
        "delete.oneoff_body" => Some("¿Eliminar '{name}' de este mes?"),
        "banner.rollover" => {
            Some("Ha empezado un mes nuevo. Copié tus ingresos y facturas recurrentes en {month}.")
        }
        "banner.recovered" => Some(
            "Tu última copia guardada faltaba o no se podía leer, así que restauré la anterior.",
        ),
        "banner.save_error" => Some("No se pudieron guardar tus últimos cambios: {error}"),
        "err.amount_empty" => Some("Escribe un importe."),
        "err.amount_zero" => Some("Escribe un importe mayor que 0."),
        "err.amount_decimals" => Some("Usa como máximo 2 decimales."),
        "err.amount_large" => Some("Ese importe es demasiado grande."),
        "err.amount_invalid" => Some("Usa un número como 520 o 520,50."),
        "err.percent_invalid" => Some("Usa un número entero del 0 al 100."),
        "err.income_label" => Some("Usa de 1 a 40 caracteres."),
        _ => None,
    }
}

fn de(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("Als bezahlt markieren"),
        "web.mark_unpaid" => Some("Als unbezahlt markieren"),
        "web.back" => Some("Zurück zu diesem Monat"),
        "month.start_next" => Some("Nächsten Monat starten"),
        "month.start_next_tooltip" => Some("{current} abschließen und {next} starten"),
        "start_next.title" => Some("{month} starten?"),
        "start_next.body" => Some(
            "{current} wird geschlossen und ist danach schreibgeschützt. Dein Einkommen, deine wiederkehrenden Rechnungen (alle offen), deine Sparquote und Ziele werden in {month} übernommen. Einmalige Rechnungen und erfasste Ausgaben bleiben in {current}.",
        ),
        "start_next.confirm" => Some("{month} starten"),
        "banner.started" => Some("{month} ist jetzt geöffnet."),
        "settings.appearance" => Some("Darstellung"),
        "settings.appearance_help" => Some("Hell, Dunkel oder Automatisch, um Windows zu folgen."),
        "theme.light" => Some("Hell"),
        "theme.dark" => Some("Dunkel"),
        "theme.auto" => Some("Automatisch"),
        "app.settings" => Some("Einstellungen"),
        "month.jan" => Some("Januar"),
        "month.feb" => Some("Februar"),
        "month.mar" => Some("März"),
        "month.apr" => Some("April"),
        "month.may" => Some("Mai"),
        "month.jun" => Some("Juni"),
        "month.jul" => Some("Juli"),
        "month.aug" => Some("August"),
        "month.sep" => Some("September"),
        "month.oct" => Some("Oktober"),
        "month.nov" => Some("November"),
        "month.dec" => Some("Dezember"),
        "month.closed" => Some("Abgeschlossen"),
        "tooltip.prev_month" => Some("Vorheriger Monat"),
        "tooltip.next_month" => Some("Nächster Monat"),
        "money.title" => Some("EINNAHMEN"),
        "money.add" => Some("Einnahme hinzufügen"),
        "money.total" => Some("Einnahmen gesamt"),
        "income.label" => Some("Bezeichnung"),
        "income.other" => Some("Sonstige Einnahmen"),
        "income.remove" => Some("Einnahmezeile entfernen"),
        "money.quick" => Some("Schnell hinzufügen"),
        "bills.title" => Some("RECHNUNGEN DIESEN MONAT"),
        "bills.add" => Some("Rechnung hinzufügen"),
        "bills.empty_title" => Some("Noch keine Rechnungen."),
        "bills.empty_body" => {
            Some("Füge Miete, Strom, Telefon hinzu — alles, was jeden Monat anfällt.")
        }
        "bills.left_to_pay" => Some("Noch zu zahlen"),
        "bills.total" => Some("Rechnungen gesamt"),
        "bills.paid_helper" => Some(
            "Eine Rechnung als bezahlt zu markieren, verfolgt nur, was noch rausgeht. Am verfügbaren Betrag ändert das nichts.",
        ),
        "bills.share" => Some("{share} des Einkommens"),
        "bills.due" => Some("Fällig am {date}"),
        "bills.paid" => Some("Bezahlt"),
        "bills.paid_on" => Some("Bezahlt am {date}"),
        "bills.no_due" => Some("Kein Fälligkeitsdatum"),
        "bills.monthly" => Some("Monatlich"),
        "bills.oneoff" => Some("Einmalig"),
        "tooltip.edit_bill" => Some("Rechnung bearbeiten"),
        "tooltip.delete_bill" => Some("Rechnung löschen"),
        "purchases.title" => Some("ERFASSTE AUSGABEN"),
        "purchases.empty_title" => Some("Noch nichts erfasst."),
        "purchases.empty_body" => {
            Some("Wenn du etwas kaufst, erfasse es hier, damit der freie Betrag stimmt.")
        }
        "purchases.total" => Some("Erfasste Ausgaben gesamt"),
        "tooltip.remove_purchase" => Some("Ausgabe entfernen"),
        "hero.kicker" => Some("DIESEN MONAT FREI ZUM AUSGEBEN"),
        "hero.empty_caption" => Some(
            "Gib unten dein Einkommen ein, um zu sehen, was diesen Monat frei zum Ausgeben ist.",
        ),
        "hero.caption" => Some("nach {bills} für Rechnungen und {savings} zurückgelegt"),
        "hero.caption_purchases" => Some(", und {purchases} an erfassten Ausgaben"),
        "hero.over" => Some("Um {amount} überschritten"),
        "legend.bills" => Some("Rechnungen {pct}"),
        "legend.savings" => Some("Sparen {pct}"),
        "legend.purchases" => Some("Ausgaben {pct}"),
        "legend.free" => Some("Frei {pct}"),
        "guide.bills_within" => Some("Rechnungen im Ziel von {target} %"),
        "guide.bills_over" => Some("Rechnungen {points} Punkte über dem Ziel von {target} %"),
        "guide.savings_on" => Some("Sparen beim Ziel von {target} %"),
        "guide.savings_below" => Some("Sparen {points} Punkte unter dem Ziel von {target} %"),
        "guide.tooltip" => Some(
            "Ein Ausgangspunkt, keine Regel: Halte die Rechnungen bei höchstens 50 % des Einkommens und lege 20 % zurück. Der freie Betrag deckt Essen, Verkehr, Freizeit und andere Ausgaben. Ändere die Ziele in den Einstellungen.",
        ),
        "hero.set_aside" => Some("Zurücklegen"),
        "hero.of_income" => Some("des Einkommens"),
        "hero.set_aside_readonly" => Some("{rate} % des Einkommens zurücklegen"),
        "tooltip.decrease_rate" => Some("Sparquote verringern"),
        "tooltip.increase_rate" => Some("Sparquote erhöhen"),
        "closed.notice" => Some("Dieser Monat ist abgeschlossen und schreibgeschützt."),
        "closed.back" => Some("Zurück zu {month}"),
        "check.kicker" => Some("KANN ICH DAS BEZAHLEN?"),
        "check.subtitle" => Some("Prüfe einen Kauf gegen das, was diesen Monat noch übrig ist."),
        "check.what" => Some("Was ist es? (optional)"),
        "check.hint" => Some("Spülmaschine"),
        "check.amount" => Some("Betrag"),
        "check.neutral_headline" => Some("Kann ich das bezahlen?"),
        "check.neutral_prompt" => {
            Some("Gib einen Betrag ein, um ihn mit dem Rest dieses Monats abzugleichen.")
        }
        "check.needs_income_headline" => Some("Gib zuerst dein Einkommen ein"),
        "check.needs_income_body" => {
            Some("Gib zuerst das Einkommen dieses Monats ein, dann sage ich es dir.")
        }
        "check.yes_headline" => Some("Ja, das kannst du bezahlen."),
        "check.yes_body" => Some("Nach {amount} hättest du diesen Monat noch {remaining} frei."),
        "check.no_headline" => Some("Diesen Monat nicht."),
        "check.no_body" => {
            Some("Dir fehlen {shortfall}. Frei sind {free}, und das kostet {amount}.")
        }
        "check.over_headline" => Some("Jetzt nicht."),
        "check.over_body" => Some(
            "Du liegst nach Rechnungen und Sparen schon um {over} über dem Einkommen. Damit würden dir {shortfall} fehlen.",
        ),
        "check.record" => Some("Ausgabe erfassen"),
        "purchase.default" => Some("Ausgabe"),
        "settings.title" => Some("Einstellungen"),
        "settings.currency" => Some("Währungssymbol"),
        "settings.currency_help" => {
            Some("1–3 Zeichen. Wird überall verwendet, wo Beträge angezeigt werden.")
        }
        "settings.currency_error" => Some("Verwende 1–3 Zeichen, z. B. €."),
        "settings.language" => Some("Sprache"),
        "settings.language_help" => Some(
            "Ändert die Texte der App und die Schnellvorschläge für Bezeichnungen. Namen, die du schon eingegeben hast, bleiben wie sie sind.",
        ),
        "settings.bills_target" => Some("Rechnungsziel (% des Einkommens)"),
        "settings.savings_target" => Some("Sparziel (% des Einkommens)"),
        "settings.targets_help" => Some(
            "Ziele gelten für diesen und künftige Monate. Frühere Monate behalten ihre eigenen.",
        ),
        "settings.guide_help" => Some(
            "Ein Ausgangspunkt, keine Regel: Rechnungen bei höchstens 50 % und Sparen bei 20 %. Der freie Betrag deckt Essen, Verkehr, Freizeit und andere Ausgaben.",
        ),
        "settings.targets_error" => {
            Some("Rechnungs- und Sparziel dürfen zusammen nicht mehr als 100 % ergeben.")
        }
        "settings.data_at" => Some("Deine Daten werden gespeichert unter"),
        "common.cancel" => Some("Abbrechen"),
        "common.save" => Some("Änderungen speichern"),
        "common.delete" => Some("Löschen"),
        "common.amount" => Some("Betrag"),
        "bill.add_title" => Some("Rechnung hinzufügen"),
        "bill.edit_title" => Some("Rechnung bearbeiten"),
        "bill.name" => Some("Name"),
        "bill.name_hint" => Some("z. B. Miete"),
        "bill.due" => Some("Fälligkeitstag (optional)"),
        "bill.due_hint" => Some("z. B. 5"),
        "bill.repeats" => Some("Wiederholt sich jeden Monat"),
        "bill.repeats_help" => Some(
            "Wird in jeden neuen Monat kopiert. Änderungen gelten hier und werden zum Standard für künftige Monate.",
        ),
        "bill.oneoff_help" => Some("Nur in diesem Monat."),
        "bill.name_error" => Some("Gib dieser Rechnung einen Namen (1–40 Zeichen)."),
        "bill.due_error" => Some("Gib einen Tag von 1 bis 31 ein oder lass das Feld leer."),
        "bill.common_bills" => Some("Häufige Rechnungen"),
        "delete.title" => Some("Rechnung löschen?"),
        "delete.repeat_body" => Some(
            "'{name}' löschen? Sie wird aus diesem Monat entfernt und erscheint in künftigen Monaten nicht mehr. Frühere Monate behalten ihre Kopie.",
        ),
        "delete.oneoff_body" => Some("'{name}' aus diesem Monat löschen?"),
        "banner.rollover" => Some(
            "Ein neuer Monat hat begonnen. Ich habe dein Einkommen und deine wiederkehrenden Rechnungen nach {month} kopiert.",
        ),
        "banner.recovered" => Some(
            "Deine letzte Speicherung fehlte oder war unlesbar, daher habe ich die vorherige Kopie wiederhergestellt.",
        ),
        "banner.save_error" => {
            Some("Deine letzten Änderungen konnten nicht gespeichert werden: {error}")
        }
        "err.amount_empty" => Some("Gib einen Betrag ein."),
        "err.amount_zero" => Some("Gib einen Betrag über 0 ein."),
        "err.amount_decimals" => Some("Verwende höchstens 2 Nachkommastellen."),
        "err.amount_large" => Some("Dieser Betrag ist zu groß."),
        "err.amount_invalid" => Some("Verwende eine Zahl wie 520 oder 520,50."),
        "err.percent_invalid" => Some("Verwende eine ganze Zahl von 0 bis 100."),
        "err.income_label" => Some("Verwende 1–40 Zeichen."),
        _ => None,
    }
}

fn zh(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("标记为已付"),
        "web.mark_unpaid" => Some("标记为未付"),
        "web.back" => Some("返回本月"),
        "month.start_next" => Some("开始下个月"),
        "month.start_next_tooltip" => Some("关闭 {current} 并开始 {next}"),
        "start_next.title" => Some("开始 {month}？"),
        "start_next.body" => Some(
            "{current} 将被关闭并变为只读。你的收入、固定账单（全部重置为未付）、储蓄比例和目标会带入 {month}。一次性账单和已记录消费留在 {current}。",
        ),
        "start_next.confirm" => Some("开始 {month}"),
        "banner.started" => Some("{month} 现已开始。"),
        "settings.appearance" => Some("外观"),
        "settings.appearance_help" => Some("浅色、深色，或跟随 Windows 自动切换。"),
        "theme.light" => Some("浅色"),
        "theme.dark" => Some("深色"),
        "theme.auto" => Some("跟随系统"),
        "app.settings" => Some("设置"),
        "month.jan" => Some("一月"),
        "month.feb" => Some("二月"),
        "month.mar" => Some("三月"),
        "month.apr" => Some("四月"),
        "month.may" => Some("五月"),
        "month.jun" => Some("六月"),
        "month.jul" => Some("七月"),
        "month.aug" => Some("八月"),
        "month.sep" => Some("九月"),
        "month.oct" => Some("十月"),
        "month.nov" => Some("十一月"),
        "month.dec" => Some("十二月"),
        "month.closed" => Some("已关闭"),
        "tooltip.prev_month" => Some("上个月"),
        "tooltip.next_month" => Some("下个月"),
        "money.title" => Some("收入"),
        "money.add" => Some("添加收入"),
        "money.total" => Some("收入合计"),
        "income.label" => Some("标签"),
        "income.other" => Some("其他收入"),
        "income.remove" => Some("删除收入项"),
        "money.quick" => Some("快速添加"),
        "bills.title" => Some("本月账单"),
        "bills.add" => Some("添加账单"),
        "bills.empty_title" => Some("还没有账单。"),
        "bills.empty_body" => Some("添加房租、电费、电话费等每月固定支出。"),
        "bills.left_to_pay" => Some("待付"),
        "bills.total" => Some("账单合计"),
        "bills.paid_helper" => Some("标记账单已付只会记录还剩多少要付，不会改变可自由支配金额。"),
        "bills.share" => Some("占收入的 {share}"),
        "bills.due" => Some("{date} 到期"),
        "bills.paid" => Some("已付"),
        "bills.paid_on" => Some("{date} 已付"),
        "bills.no_due" => Some("无到期日"),
        "bills.monthly" => Some("每月重复"),
        "bills.oneoff" => Some("仅一次"),
        "tooltip.edit_bill" => Some("编辑账单"),
        "tooltip.delete_bill" => Some("删除账单"),
        "purchases.title" => Some("已记录消费"),
        "purchases.empty_title" => Some("还没有记录。"),
        "purchases.empty_body" => Some("买东西后记在这里，可自由支配金额才更准确。"),
        "purchases.total" => Some("已记录合计"),
        "tooltip.remove_purchase" => Some("删除消费"),
        "hero.kicker" => Some("本月可自由支配"),
        "hero.empty_caption" => Some("在下方输入收入，看看这个月还能自由支配多少。"),
        "hero.caption" => Some("扣除账单 {bills} 和预留储蓄 {savings} 后"),
        "hero.caption_purchases" => Some("，再减去已记录消费 {purchases}"),
        "hero.over" => Some("超出 {amount}"),
        "legend.bills" => Some("账单 {pct}"),
        "legend.savings" => Some("储蓄 {pct}"),
        "legend.purchases" => Some("消费 {pct}"),
        "legend.free" => Some("可支配 {pct}"),
        "guide.bills_within" => Some("账单在 {target}% 目标内"),
        "guide.bills_over" => Some("账单超出 {target}% 目标 {points} 个百分点"),
        "guide.savings_on" => Some("储蓄达到 {target}% 目标"),
        "guide.savings_below" => Some("储蓄低于 {target}% 目标 {points} 个百分点"),
        "guide.tooltip" => Some(
            "这只是起点，不是硬性规定：账单控制在收入的 50% 以内，储蓄 20%。可自由支配金额用于餐饮、交通、娱乐等消费。可在设置中修改目标。",
        ),
        "hero.set_aside" => Some("预留"),
        "hero.of_income" => Some("的收入"),
        "hero.set_aside_readonly" => Some("预留收入的 {rate}%"),
        "tooltip.decrease_rate" => Some("降低储蓄比例"),
        "tooltip.increase_rate" => Some("提高储蓄比例"),
        "closed.notice" => Some("本月已关闭，仅供查看。"),
        "closed.back" => Some("返回 {month}"),
        "check.kicker" => Some("这笔钱能花吗？"),
        "check.subtitle" => Some("看看这笔消费会不会超出本月剩余额度。"),
        "check.what" => Some("买什么？（可选）"),
        "check.hint" => Some("洗碗机"),
        "check.amount" => Some("金额"),
        "check.neutral_headline" => Some("这笔钱能花吗？"),
        "check.neutral_prompt" => Some("输入金额，看看本月剩余额度够不够。"),
        "check.needs_income_headline" => Some("请先添加收入"),
        "check.needs_income_body" => Some("请先添加本月收入，我才能告诉你。"),
        "check.yes_headline" => Some("可以，这笔钱能花。"),
        "check.yes_body" => Some("花掉 {amount} 后，本月还可自由支配 {remaining}。"),
        "check.no_headline" => Some("这个月不行。"),
        "check.no_body" => Some("还差 {shortfall}。目前可自由支配 {free}，这笔消费需要 {amount}。"),
        "check.over_headline" => Some("现在不行。"),
        "check.over_body" => {
            Some("扣除账单和储蓄后，你已经超支 {over}。再花这笔钱会差 {shortfall}。")
        }
        "check.record" => Some("记录这笔消费"),
        "purchase.default" => Some("消费"),
        "settings.title" => Some("设置"),
        "settings.currency" => Some("货币符号"),
        "settings.currency_help" => Some("1–3 个字符。所有显示金额的地方都会用到。"),
        "settings.currency_error" => Some("请输入 1–3 个字符，例如 €。"),
        "settings.language" => Some("语言"),
        "settings.language_help" => Some("更改应用文字和快速标签建议。已经输入的名称保持不变。"),
        "settings.bills_target" => Some("账单目标（占收入 %）"),
        "settings.savings_target" => Some("储蓄目标（占收入 %）"),
        "settings.targets_help" => Some("目标适用于本月及以后月份，过去的月份保留各自设置。"),
        "settings.guide_help" => Some(
            "这只是起点，不是硬性规定：账单不超过 50%，储蓄 20%。可自由支配金额用于餐饮、交通、娱乐等消费。",
        ),
        "settings.targets_error" => Some("账单目标和储蓄目标合计不能超过 100%。"),
        "settings.data_at" => Some("你的数据保存在"),
        "common.cancel" => Some("取消"),
        "common.save" => Some("保存更改"),
        "common.delete" => Some("删除"),
        "common.amount" => Some("金额"),
        "bill.add_title" => Some("添加账单"),
        "bill.edit_title" => Some("编辑账单"),
        "bill.name" => Some("名称"),
        "bill.name_hint" => Some("例如：房租"),
        "bill.due" => Some("到期日（可选）"),
        "bill.due_hint" => Some("例如：5"),
        "bill.repeats" => Some("每月重复"),
        "bill.repeats_help" => {
            Some("会复制到每个新月份。修改会应用到这个月，并成为以后月份的默认值。")
        }
        "bill.oneoff_help" => Some("仅本月有效。"),
        "bill.name_error" => Some("请填写账单名称（1–40 个字符）。"),
        "bill.due_error" => Some("请输入 1 到 31 之间的日期，或留空。"),
        "bill.common_bills" => Some("常见账单"),
        "delete.title" => Some("删除账单？"),
        "delete.repeat_body" => {
            Some("删除“{name}”？它会从这个月移除，以后月份也不会出现。过去的月份保留原记录。")
        }
        "delete.oneoff_body" => Some("从这个月删除“{name}”？"),
        "banner.rollover" => Some("新的一个月开始了。我已将你的收入和固定账单复制到 {month}。"),
        "banner.recovered" => Some("最近一次保存缺失或无法读取，因此恢复了上一个副本。"),
        "banner.save_error" => Some("无法保存最新更改：{error}"),
        "err.amount_empty" => Some("请输入金额。"),
        "err.amount_zero" => Some("请输入大于 0 的金额。"),
        "err.amount_decimals" => Some("最多保留 2 位小数。"),
        "err.amount_large" => Some("金额太大了。"),
        "err.amount_invalid" => Some("请输入数字，例如 520 或 520.50。"),
        "err.percent_invalid" => Some("请输入 0 到 100 之间的整数。"),
        "err.income_label" => Some("请填写 1–40 个字符。"),
        _ => None,
    }
}

fn ja(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("支払い済みにする"),
        "web.mark_unpaid" => Some("未払いに戻す"),
        "web.back" => Some("今月に戻る"),
        "month.start_next" => Some("次の月を始める"),
        "month.start_next_tooltip" => Some("{current} を閉じて {next} を始める"),
        "start_next.title" => Some("{month} を始めますか？"),
        "start_next.body" => Some(
            "{current} は閉じられ、閲覧のみになります。収入、毎月の請求書（すべて未払いにリセット）、貯蓄率、目標は {month} に引き継がれます。単発の請求書と記録した購入は {current} に残ります。",
        ),
        "start_next.confirm" => Some("{month} を始める"),
        "banner.started" => Some("{month} が開かれました。"),
        "settings.appearance" => Some("外観"),
        "settings.appearance_help" => Some("ライト、ダーク、または Windows に合わせて自動。"),
        "theme.light" => Some("ライト"),
        "theme.dark" => Some("ダーク"),
        "theme.auto" => Some("自動"),
        "app.settings" => Some("設定"),
        "month.jan" => Some("1月"),
        "month.feb" => Some("2月"),
        "month.mar" => Some("3月"),
        "month.apr" => Some("4月"),
        "month.may" => Some("5月"),
        "month.jun" => Some("6月"),
        "month.jul" => Some("7月"),
        "month.aug" => Some("8月"),
        "month.sep" => Some("9月"),
        "month.oct" => Some("10月"),
        "month.nov" => Some("11月"),
        "month.dec" => Some("12月"),
        "month.closed" => Some("締め切り済み"),
        "tooltip.prev_month" => Some("前の月"),
        "tooltip.next_month" => Some("次の月"),
        "money.title" => Some("収入"),
        "money.add" => Some("収入を追加"),
        "money.total" => Some("収入合計"),
        "income.label" => Some("ラベル"),
        "income.other" => Some("その他の収入"),
        "income.remove" => Some("収入の行を削除"),
        "money.quick" => Some("クイック追加"),
        "bills.title" => Some("今月の請求"),
        "bills.add" => Some("請求を追加"),
        "bills.empty_title" => Some("請求はまだありません。"),
        "bills.empty_body" => Some("家賃や電気代、電話代など、毎月発生するものを追加しましょう。"),
        "bills.left_to_pay" => Some("残りの支払い"),
        "bills.total" => Some("請求合計"),
        "bills.paid_helper" => Some(
            "請求を支払い済みにしても、あと何を支払うかが記録されるだけです。自由に使える金額は変わりません。",
        ),
        "bills.share" => Some("収入の {share}"),
        "bills.due" => Some("{date} が期限"),
        "bills.paid" => Some("支払い済み"),
        "bills.paid_on" => Some("{date} に支払い済み"),
        "bills.no_due" => Some("期限なし"),
        "bills.monthly" => Some("毎月"),
        "bills.oneoff" => Some("1回のみ"),
        "tooltip.edit_bill" => Some("請求を編集"),
        "tooltip.delete_bill" => Some("請求を削除"),
        "purchases.title" => Some("記録した購入"),
        "purchases.empty_title" => Some("まだ何も記録されていません。"),
        "purchases.empty_body" => {
            Some("何か買ったらここに記録して、自由に使える金額を正確に保ちましょう。")
        }
        "purchases.total" => Some("記録合計"),
        "tooltip.remove_purchase" => Some("購入を削除"),
        "hero.kicker" => Some("今月自由に使える金額"),
        "hero.empty_caption" => Some("下に収入を入力すると、自由に使える金額がわかります。"),
        "hero.caption" => Some("請求 {bills} と貯蓄 {savings} を確保したあと"),
        "hero.caption_purchases" => Some("、記録した購入 {purchases} を差し引いて"),
        "hero.over" => Some("{amount} の超過"),
        "legend.bills" => Some("請求 {pct}"),
        "legend.savings" => Some("貯蓄 {pct}"),
        "legend.purchases" => Some("購入 {pct}"),
        "legend.free" => Some("自由 {pct}"),
        "guide.bills_within" => Some("請求は目標 {target}% 以内"),
        "guide.bills_over" => Some("請求が目標 {target}% を {points} ポイント超過"),
        "guide.savings_on" => Some("貯蓄は目標 {target}% 達成"),
        "guide.savings_below" => Some("貯蓄が目標 {target}% を {points} ポイント下回る"),
        "guide.tooltip" => Some(
            "あくまで目安で、ルールではありません。請求は収入の 50% 以内、貯蓄は 20% を目安にしましょう。自由に使える金額は食費、交通費、娯楽などの購入に使えます。目標は設定で変更できます。",
        ),
        "hero.set_aside" => Some("取り分ける"),
        "hero.of_income" => Some("収入のうち"),
        "hero.set_aside_readonly" => Some("収入の {rate}% を取り分ける"),
        "tooltip.decrease_rate" => Some("貯蓄率を下げる"),
        "tooltip.increase_rate" => Some("貯蓄率を上げる"),
        "closed.notice" => Some("この月は締め切られており、閲覧のみです。"),
        "closed.back" => Some("{month} に戻る"),
        "check.kicker" => Some("これ、支払える？"),
        "check.subtitle" => Some("今月の残りで買えるか試してみましょう。"),
        "check.what" => Some("何を買いますか？（任意）"),
        "check.hint" => Some("食洗機"),
        "check.amount" => Some("金額"),
        "check.neutral_headline" => Some("支払える？"),
        "check.neutral_prompt" => Some("金額を入力すると、今月の残りと比べられます。"),
        "check.needs_income_headline" => Some("まず収入を追加しましょう"),
        "check.needs_income_body" => Some("今月の収入を先に追加すると、支払えるかわかります。"),
        "check.yes_headline" => Some("はい、支払えます。"),
        "check.yes_body" => Some("{amount} を使っても、今月はあと {remaining} 自由に使えます。"),
        "check.no_headline" => Some("今月は無理です。"),
        "check.no_body" => Some(
            "{shortfall} 足りません。自由に使えるのは {free} で、これには {amount} かかります。",
        ),
        "check.over_headline" => Some("今は無理です。"),
        "check.over_body" => Some(
            "請求と貯蓄を引くと、すでに {over} 超過しています。これを使うと {shortfall} 足りなくなります。",
        ),
        "check.record" => Some("購入を記録"),
        "purchase.default" => Some("購入"),
        "settings.title" => Some("設定"),
        "settings.currency" => Some("通貨記号"),
        "settings.currency_help" => Some("1〜3文字。金額を表示するすべての場所で使われます。"),
        "settings.currency_error" => Some("1〜3文字で入力してください（例：€）。"),
        "settings.language" => Some("言語"),
        "settings.language_help" => {
            Some("アプリ内の文字とラベルの候補を変更します。入力済みの名前はそのまま残ります。")
        }
        "settings.bills_target" => Some("請求の目標（収入に対する %）"),
        "settings.savings_target" => Some("貯蓄の目標（収入に対する %）"),
        "settings.targets_help" => {
            Some("目標は今月と今後の月に適用されます。過去の月はそれぞれの設定を保ちます。")
        }
        "settings.guide_help" => Some(
            "あくまで目安で、ルールではありません。請求は 50% 以内、貯蓄は 20% を目安にしましょう。自由に使える金額は食費、交通費、娯楽などの購入に使えます。",
        ),
        "settings.targets_error" => Some("請求と貯蓄の目標は合計 100% を超えられません。"),
        "settings.data_at" => Some("データの保存先"),
        "common.cancel" => Some("キャンセル"),
        "common.save" => Some("変更を保存"),
        "common.delete" => Some("削除"),
        "common.amount" => Some("金額"),
        "bill.add_title" => Some("請求を追加"),
        "bill.edit_title" => Some("請求を編集"),
        "bill.name" => Some("名前"),
        "bill.name_hint" => Some("例：家賃"),
        "bill.due" => Some("支払日（任意）"),
        "bill.due_hint" => Some("例：5"),
        "bill.repeats" => Some("毎月繰り返す"),
        "bill.repeats_help" => {
            Some("新しい月ごとにコピーされます。変更は今月に反映され、今後の月の既定値になります。")
        }
        "bill.oneoff_help" => Some("今月のみ。"),
        "bill.name_error" => Some("請求の名前を入力してください（1〜40文字）。"),
        "bill.due_error" => Some("1〜31 の日を入力するか、空欄にしてください。"),
        "bill.common_bills" => Some("よくある請求"),
        "delete.title" => Some("請求を削除しますか？"),
        "delete.repeat_body" => Some(
            "「{name}」を削除しますか？今月から削除され、今後の月には表示されません。過去の月には残ります。",
        ),
        "delete.oneoff_body" => Some("今月から「{name}」を削除しますか？"),
        "banner.rollover" => {
            Some("新しい月になりました。収入と毎月の請求を {month} にコピーしました。")
        }
        "banner.recovered" => {
            Some("最新の保存データが見つからないか読み取れなかったため、前のコピーを復元しました。")
        }
        "banner.save_error" => Some("最新の変更を保存できませんでした：{error}"),
        "err.amount_empty" => Some("金額を入力してください。"),
        "err.amount_zero" => Some("0 より大きい金額を入力してください。"),
        "err.amount_decimals" => Some("小数点以下は 2 桁までにしてください。"),
        "err.amount_large" => Some("金額が大きすぎます。"),
        "err.amount_invalid" => Some("520 や 520.50 のような数字を入力してください。"),
        "err.percent_invalid" => Some("0 から 100 までの整数を入力してください。"),
        "err.income_label" => Some("1〜40文字で入力してください。"),
        _ => None,
    }
}

fn ko(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("납부 완료로 표시"),
        "web.mark_unpaid" => Some("미납으로 되돌리기"),
        "web.back" => Some("이번 달로 돌아가기"),
        "month.start_next" => Some("다음 달 시작"),
        "month.start_next_tooltip" => Some("{current} 닫고 {next} 시작"),
        "start_next.title" => Some("{month} 시작할까요?"),
        "start_next.body" => Some(
            "이 달({current})이 닫히고 읽기 전용이 돼요. 수입, 반복 청구서(모두 미납으로 초기화), 저축률, 목표는 {month}에 그대로 이어져요. 일회성 청구서와 기록한 구매는 이 달({current})에 남아요.",
        ),
        "start_next.confirm" => Some("{month} 시작"),
        "banner.started" => Some("{month} 예산이 열렸어요."),
        "settings.appearance" => Some("화면 모드"),
        "settings.appearance_help" => Some("라이트, 다크, 또는 Windows 설정에 맞춰 자동."),
        "theme.light" => Some("라이트"),
        "theme.dark" => Some("다크"),
        "theme.auto" => Some("자동"),
        "app.settings" => Some("설정"),
        "month.jan" => Some("1월"),
        "month.feb" => Some("2월"),
        "month.mar" => Some("3월"),
        "month.apr" => Some("4월"),
        "month.may" => Some("5월"),
        "month.jun" => Some("6월"),
        "month.jul" => Some("7월"),
        "month.aug" => Some("8월"),
        "month.sep" => Some("9월"),
        "month.oct" => Some("10월"),
        "month.nov" => Some("11월"),
        "month.dec" => Some("12월"),
        "month.closed" => Some("마감됨"),
        "tooltip.prev_month" => Some("이전 달"),
        "tooltip.next_month" => Some("다음 달"),
        "money.title" => Some("수입"),
        "money.add" => Some("수입 추가"),
        "money.total" => Some("총수입"),
        "income.label" => Some("항목 이름"),
        "income.other" => Some("기타 수입"),
        "income.remove" => Some("수입 항목 삭제"),
        "money.quick" => Some("빠른 추가"),
        "bills.title" => Some("이번 달 청구서"),
        "bills.add" => Some("청구서 추가"),
        "bills.empty_title" => Some("아직 청구서가 없어요."),
        "bills.empty_body" => Some("월세, 전기세, 전화비처럼 매달 나가는 항목을 추가해 보세요."),
        "bills.left_to_pay" => Some("남은 납부액"),
        "bills.total" => Some("청구서 합계"),
        "bills.paid_helper" => Some(
            "청구서를 납부 완료로 표시해도 남은 납부액만 바뀝니다. 자유롭게 쓸 수 있는 금액은 그대로예요.",
        ),
        "bills.share" => Some("수입의 {share}"),
        "bills.due" => Some("{date} 납부"),
        "bills.paid" => Some("납부 완료"),
        "bills.paid_on" => Some("{date} 납부 완료"),
        "bills.no_due" => Some("납부일 없음"),
        "bills.monthly" => Some("매월 반복"),
        "bills.oneoff" => Some("일회성"),
        "tooltip.edit_bill" => Some("청구서 수정"),
        "tooltip.delete_bill" => Some("청구서 삭제"),
        "purchases.title" => Some("기록한 구매"),
        "purchases.empty_title" => Some("아직 기록한 구매가 없어요."),
        "purchases.empty_body" => {
            Some("무언가를 사면 여기에 기록해서 자유 금액을 정확하게 유지하세요.")
        }
        "purchases.total" => Some("기록 합계"),
        "tooltip.remove_purchase" => Some("구매 삭제"),
        "hero.kicker" => Some("이번 달 자유롭게 쓸 수 있는 금액"),
        "hero.empty_caption" => Some("아래에 수입을 입력하면 자유롭게 쓸 수 있는 금액이 보여요."),
        "hero.caption" => Some("청구서 {bills}와 저축 {savings}을 빼고"),
        "hero.caption_purchases" => Some(", 기록한 구매 {purchases}까지 빼면"),
        "hero.over" => Some("{amount} 초과"),
        "legend.bills" => Some("청구서 {pct}"),
        "legend.savings" => Some("저축 {pct}"),
        "legend.purchases" => Some("구매 {pct}"),
        "legend.free" => Some("자유 {pct}"),
        "guide.bills_within" => Some("청구서가 목표 {target}% 이내"),
        "guide.bills_over" => Some("청구서가 목표 {target}%보다 {points}포인트 높음"),
        "guide.savings_on" => Some("저축이 목표 {target}% 달성"),
        "guide.savings_below" => Some("저축이 목표 {target}%보다 {points}포인트 낮음"),
        "guide.tooltip" => Some(
            "규칙이 아닌 출발점이에요. 청구서는 수입의 50% 이하, 저축은 20%를 목표로 해 보세요. 자유롭게 쓸 수 있는 금액은 식비, 교통비, 여가 등에 씁니다. 설정에서 목표를 바꿀 수 있어요.",
        ),
        "hero.set_aside" => Some("떼어 두기"),
        "hero.of_income" => Some("수입 중"),
        "hero.set_aside_readonly" => Some("수입의 {rate}% 떼어 두기"),
        "tooltip.decrease_rate" => Some("저축 비율 낮추기"),
        "tooltip.increase_rate" => Some("저축 비율 높이기"),
        "closed.notice" => Some("이번 달은 마감되어 읽기만 할 수 있어요."),
        "closed.back" => Some("{month}로 돌아가기"),
        "check.kicker" => Some("이거 낼 수 있을까요?"),
        "check.subtitle" => Some("이번 달 남은 금액으로 구매 가능한지 확인해 보세요."),
        "check.what" => Some("무엇인가요? (선택)"),
        "check.hint" => Some("식기세척기"),
        "check.amount" => Some("금액"),
        "check.neutral_headline" => Some("낼 수 있을까요?"),
        "check.neutral_prompt" => Some("금액을 입력하면 이번 달 남은 금액과 비교해 드려요."),
        "check.needs_income_headline" => Some("먼저 수입을 추가하세요"),
        "check.needs_income_body" => Some("이번 달 수입을 먼저 추가하면 알려 드릴게요."),
        "check.yes_headline" => Some("네, 낼 수 있어요."),
        "check.yes_body" => {
            Some("지출액이 {amount}인데도 이번 달에는 {remaining}이 자유롭게 남아요.")
        }
        "check.no_headline" => Some("이번 달은 안 돼요."),
        "check.no_body" => {
            Some("{shortfall}만큼 부족해요. 자유 금액은 {free}이고, 이 구매에는 {amount}이 들어요.")
        }
        "check.over_headline" => Some("지금은 안 돼요."),
        "check.over_body" => {
            Some("청구서와 저축을 빼면 이미 {over} 초과예요. 이걸 사면 {shortfall}만큼 부족해져요.")
        }
        "check.record" => Some("구매 기록"),
        "purchase.default" => Some("구매"),
        "settings.title" => Some("설정"),
        "settings.currency" => Some("통화 기호"),
        "settings.currency_help" => Some("1~3자. 금액이 표시되는 모든 곳에 쓰여요."),
        "settings.currency_error" => Some("1~3자로 입력하세요. 예: €."),
        "settings.language" => Some("언어"),
        "settings.language_help" => {
            Some("앱의 텍스트와 빠른 라벨 추천을 바꿔요. 이미 입력한 이름은 그대로 남아요.")
        }
        "settings.bills_target" => Some("청구서 목표 (수입의 %)"),
        "settings.savings_target" => Some("저축 목표 (수입의 %)"),
        "settings.targets_help" => {
            Some("목표는 이번 달과 앞으로의 달에 적용돼요. 지난 달은 각자의 설정을 유지해요.")
        }
        "settings.guide_help" => Some(
            "규칙이 아닌 출발점이에요. 청구서는 50% 이하, 저축은 20%를 목표로 해 보세요. 자유롭게 쓸 수 있는 금액은 식비, 교통비, 여가 등에 씁니다.",
        ),
        "settings.targets_error" => Some("청구서와 저축 목표를 합쳐 100%를 넘을 수 없어요."),
        "settings.data_at" => Some("데이터 저장 위치"),
        "common.cancel" => Some("취소"),
        "common.save" => Some("변경 사항 저장"),
        "common.delete" => Some("삭제"),
        "common.amount" => Some("금액"),
        "bill.add_title" => Some("청구서 추가"),
        "bill.edit_title" => Some("청구서 수정"),
        "bill.name" => Some("이름"),
        "bill.name_hint" => Some("예: 월세"),
        "bill.due" => Some("납부일 (선택)"),
        "bill.due_hint" => Some("예: 5"),
        "bill.repeats" => Some("매월 반복"),
        "bill.repeats_help" => {
            Some("새 달마다 복사돼요. 변경 사항은 이번 달에 적용되고 앞으로의 달 기본값이 돼요.")
        }
        "bill.oneoff_help" => Some("이번 달에만 적용돼요."),
        "bill.name_error" => Some("청구서 이름을 입력하세요 (1~40자)."),
        "bill.due_error" => Some("1~31 사이의 날짜를 입력하거나 비워 두세요."),
        "bill.common_bills" => Some("자주 쓰는 청구서"),
        "delete.title" => Some("청구서를 삭제할까요?"),
        "delete.repeat_body" => Some(
            "'{name}' 청구서를 삭제할까요? 이번 달에서 빠지고 앞으로의 달에도 나타나지 않아요. 지난 달은 원래 항목을 유지해요.",
        ),
        "delete.oneoff_body" => Some("이번 달에서 '{name}' 청구서를 삭제할까요?"),
        "banner.rollover" => Some("새 달이 시작됐어요. 수입과 반복 청구서를 {month}에 복사했어요."),
        "banner.recovered" => {
            Some("최근 저장 파일이 없거나 읽을 수 없어서 이전 사본을 복구했어요.")
        }
        "banner.save_error" => Some("최근 변경 사항을 저장하지 못했어요: {error}"),
        "err.amount_empty" => Some("금액을 입력하세요."),
        "err.amount_zero" => Some("0보다 큰 금액을 입력하세요."),
        "err.amount_decimals" => Some("소수점은 최대 2자리까지 쓰세요."),
        "err.amount_large" => Some("금액이 너무 커요."),
        "err.amount_invalid" => Some("520 또는 520.50 같은 숫자를 입력하세요."),
        "err.percent_invalid" => Some("0에서 100 사이의 정수를 입력하세요."),
        "err.income_label" => Some("1~40자로 입력하세요."),
        _ => None,
    }
}

fn ar(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("تحديد كمدفوع"),
        "web.mark_unpaid" => Some("تحديد كغير مدفوع"),
        "web.back" => Some("العودة إلى هذا الشهر"),
        "month.start_next" => Some("بدء الشهر التالي"),
        "month.start_next_tooltip" => Some("إغلاق {current} وبدء {next}"),
        "start_next.title" => Some("بدء {month}؟"),
        "start_next.body" => Some(
            "سيُغلق {current} ويصبح للقراءة فقط. ستنتقل دخلك وفواتيرك المتكررة (جميعها غير مدفوعة) ونسبة ادخارك وأهدافك إلى {month}. أما الفواتير لمرة واحدة والمشتريات المسجلة فتبقى في {current}.",
        ),
        "start_next.confirm" => Some("بدء {month}"),
        "banner.started" => Some("{month} مفتوح الآن."),
        "settings.appearance" => Some("المظهر"),
        "settings.appearance_help" => Some("فاتح أو داكن أو تلقائي لمتابعة إعدادات Windows."),
        "theme.light" => Some("فاتح"),
        "theme.dark" => Some("داكن"),
        "theme.auto" => Some("تلقائي"),
        "app.settings" => Some("الإعدادات"),
        "month.jan" => Some("يناير"),
        "month.feb" => Some("فبراير"),
        "month.mar" => Some("مارس"),
        "month.apr" => Some("أبريل"),
        "month.may" => Some("مايو"),
        "month.jun" => Some("يونيو"),
        "month.jul" => Some("يوليو"),
        "month.aug" => Some("أغسطس"),
        "month.sep" => Some("سبتمبر"),
        "month.oct" => Some("أكتوبر"),
        "month.nov" => Some("نوفمبر"),
        "month.dec" => Some("ديسمبر"),
        "month.closed" => Some("مغلق"),
        "tooltip.prev_month" => Some("الشهر السابق"),
        "tooltip.next_month" => Some("الشهر التالي"),
        "money.title" => Some("الدخل"),
        "money.add" => Some("إضافة دخل"),
        "money.total" => Some("إجمالي الدخل"),
        "income.label" => Some("التسمية"),
        "income.other" => Some("دخل آخر"),
        "income.remove" => Some("إزالة بند الدخل"),
        "money.quick" => Some("إضافة سريعة"),
        "bills.title" => Some("فواتير هذا الشهر"),
        "bills.add" => Some("إضافة فاتورة"),
        "bills.empty_title" => Some("لا توجد فواتير بعد."),
        "bills.empty_body" => Some("أضف الإيجار والكهرباء والهاتف — كل ما يتكرر كل شهر."),
        "bills.left_to_pay" => Some("المتبقي للدفع"),
        "bills.total" => Some("إجمالي الفواتير"),
        "bills.paid_helper" => {
            Some("تحديد الفاتورة كمدفوعة يتابع فقط ما بقي للدفع، ولا يغيّر المبلغ المتاح للإنفاق.")
        }
        "bills.share" => Some("{share} من الدخل"),
        "bills.due" => Some("مستحقة في {date}"),
        "bills.paid" => Some("مدفوعة"),
        "bills.paid_on" => Some("مدفوعة في {date}"),
        "bills.no_due" => Some("بلا تاريخ استحقاق"),
        "bills.monthly" => Some("شهري"),
        "bills.oneoff" => Some("مرة واحدة"),
        "tooltip.edit_bill" => Some("تعديل الفاتورة"),
        "tooltip.delete_bill" => Some("حذف الفاتورة"),
        "purchases.title" => Some("المشتريات المسجلة"),
        "purchases.empty_title" => Some("لم يُسجَّل شيء بعد."),
        "purchases.empty_body" => Some("عندما تشتري شيئًا، سجّله هنا ليبقى المبلغ المتاح دقيقًا."),
        "purchases.total" => Some("إجمالي المسجل"),
        "tooltip.remove_purchase" => Some("إزالة الشراء"),
        "hero.kicker" => Some("المتاح للإنفاق هذا الشهر"),
        "hero.empty_caption" => Some("أدخل دخلك أدناه لمعرفة المتاح للإنفاق."),
        "hero.caption" => Some("بعد تخصيص {bills} للفواتير و{savings} للادخار"),
        "hero.caption_purchases" => Some("، و{purchases} لمشتريات مسجلة"),
        "hero.over" => Some("تجاوز بمقدار {amount}"),
        "legend.bills" => Some("الفواتير {pct}"),
        "legend.savings" => Some("الادخار {pct}"),
        "legend.purchases" => Some("المشتريات {pct}"),
        "legend.free" => Some("المتاح {pct}"),
        "guide.bills_within" => Some("الفواتير ضمن هدف {target}%"),
        "guide.bills_over" => Some("الفواتير أعلى من هدف {target}% بـ {points} نقطة"),
        "guide.savings_on" => Some("الادخار عند هدف {target}%"),
        "guide.savings_below" => Some("الادخار أقل من هدف {target}% بـ {points} نقطة"),
        "guide.tooltip" => Some(
            "نقطة بداية لا قاعدة: أبقِ الفواتير عند 50% من الدخل أو أقل وادّخر 20%. المبلغ المتاح للإنفاق يغطي الطعام والمواصلات والترفيه والمشتريات الأخرى. غيّر الأهداف من الإعدادات.",
        ),
        "hero.set_aside" => Some("خصّص"),
        "hero.of_income" => Some("من الدخل"),
        "hero.set_aside_readonly" => Some("خصّص {rate}% من الدخل"),
        "tooltip.decrease_rate" => Some("خفّض نسبة الادخار"),
        "tooltip.increase_rate" => Some("ارفع نسبة الادخار"),
        "closed.notice" => Some("هذا الشهر مغلق وللقراءة فقط."),
        "closed.back" => Some("العودة إلى {month}"),
        "check.kicker" => Some("هل أستطيع دفع هذا؟"),
        "check.subtitle" => Some("اختبر عملية شراء مقابل ما بقي هذا الشهر."),
        "check.what" => Some("ما هو؟ (اختياري)"),
        "check.hint" => Some("غسالة صحون"),
        "check.amount" => Some("المبلغ"),
        "check.neutral_headline" => Some("هل يمكنني دفع هذا؟"),
        "check.neutral_prompt" => Some("أدخل مبلغًا لاختباره مقابل ما بقي هذا الشهر."),
        "check.needs_income_headline" => Some("أضف دخلك أولًا"),
        "check.needs_income_body" => Some("أضف دخل هذا الشهر أولًا، ثم أخبرك."),
        "check.yes_headline" => Some("نعم، تستطيع دفع هذا."),
        "check.yes_body" => Some("بعد {amount}، سيبقى لديك {remaining} متاحًا هذا الشهر."),
        "check.no_headline" => Some("ليس هذا الشهر."),
        "check.no_body" => Some("ينقصك {shortfall}. المتاح {free} وهذا يكلف {amount}."),
        "check.over_headline" => Some("ليس الآن."),
        "check.over_body" => Some(
            "أنت متجاوز بالفعل بـ {over} بعد الفواتير والادخار. مع هذا الشراء سينقصك {shortfall}.",
        ),
        "check.record" => Some("سجّل الشراء"),
        "purchase.default" => Some("شراء"),
        "settings.title" => Some("الإعدادات"),
        "settings.currency" => Some("رمز العملة"),
        "settings.currency_help" => Some("من 1 إلى 3 أحرف. يُستخدم في كل مكان تُعرض فيه المبالغ."),
        "settings.currency_error" => Some("استخدم من 1 إلى 3 أحرف، مثل €."),
        "settings.language" => Some("اللغة"),
        "settings.language_help" => {
            Some("يغيّر نصوص التطبيق واقتراحات التسميات السريعة. الأسماء التي أدخلتها تبقى كما هي.")
        }
        "settings.bills_target" => Some("هدف الفواتير (% من الدخل)"),
        "settings.savings_target" => Some("هدف الادخار (% من الدخل)"),
        "settings.targets_help" => {
            Some("تنطبق الأهداف على هذا الشهر والأشهر القادمة. تحتفظ الأشهر الماضية بأهدافها.")
        }
        "settings.guide_help" => Some(
            "نقطة بداية لا قاعدة: الفواتير عند 50% أو أقل والادخار 20%. المبلغ المتاح للإنفاق يغطي الطعام والمواصلات والترفيه والمشتريات الأخرى.",
        ),
        "settings.targets_error" => Some("لا يمكن أن يتجاوز مجموع هدفي الفواتير والادخار 100%."),
        "settings.data_at" => Some("تُحفظ بياناتك في"),
        "common.cancel" => Some("إلغاء"),
        "common.save" => Some("حفظ التغييرات"),
        "common.delete" => Some("حذف"),
        "common.amount" => Some("المبلغ"),
        "bill.add_title" => Some("إضافة فاتورة"),
        "bill.edit_title" => Some("تعديل الفاتورة"),
        "bill.name" => Some("الاسم"),
        "bill.name_hint" => Some("مثال: الإيجار"),
        "bill.due" => Some("يوم الاستحقاق (اختياري)"),
        "bill.due_hint" => Some("مثال: 5"),
        "bill.repeats" => Some("يتكرر كل شهر"),
        "bill.repeats_help" => {
            Some("يُنسخ إلى كل شهر جديد. تُطبَّق التغييرات هنا وتصبح الافتراضي للأشهر القادمة.")
        }
        "bill.oneoff_help" => Some("هذا الشهر فقط."),
        "bill.name_error" => Some("أدخل اسمًا لهذه الفاتورة (من 1 إلى 40 حرفًا)."),
        "bill.due_error" => Some("أدخل يومًا من 1 إلى 31، أو اتركه فارغًا."),
        "bill.common_bills" => Some("فواتير شائعة"),
        "delete.title" => Some("حذف الفاتورة؟"),
        "delete.repeat_body" => Some(
            "حذف «{name}»؟ ستُزال من هذا الشهر ولن تظهر في الأشهر القادمة. تحتفظ الأشهر الماضية بنسختها.",
        ),
        "delete.oneoff_body" => Some("حذف «{name}» من هذا الشهر؟"),
        "banner.rollover" => Some("بدأ شهر جديد. نسخت دخلك وفواتيرك المتكررة إلى {month}."),
        "banner.recovered" => {
            Some("كانت آخر نسخة محفوظة مفقودة أو غير قابلة للقراءة، لذا استعدت النسخة السابقة.")
        }
        "banner.save_error" => Some("تعذّر حفظ آخر تغييراتك: {error}"),
        "err.amount_empty" => Some("أدخل مبلغًا."),
        "err.amount_zero" => Some("أدخل مبلغًا أكبر من 0."),
        "err.amount_decimals" => Some("استخدم منزلتين عشريتين كحد أقصى."),
        "err.amount_large" => Some("هذا المبلغ كبير جدًا."),
        "err.amount_invalid" => Some("استخدم رقمًا مثل 520 أو 520,50."),
        "err.percent_invalid" => Some("استخدم عددًا صحيحًا من 0 إلى 100."),
        "err.income_label" => Some("استخدم من 1 إلى 40 حرفًا."),
        _ => None,
    }
}

fn hi(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("भुगतान हो गया चिह्नित करें"),
        "web.mark_unpaid" => Some("भुगतान बाकी चिह्नित करें"),
        "web.back" => Some("इस महीने पर वापस जाएँ"),
        "month.start_next" => Some("अगला महीना शुरू करें"),
        "month.start_next_tooltip" => Some("{current} बंद करें और {next} शुरू करें"),
        "start_next.title" => Some("{month} शुरू करें?"),
        "start_next.body" => Some(
            "{current} बंद हो जाएगा और केवल पढ़ने के लिए रहेगा। आपकी आय, आवर्ती बिल (सभी का भुगतान बाकी), बचत दर और लक्ष्य {month} में चले जाएँगे। एक बार वाले बिल और दर्ज खरीदारी {current} में रहेंगी।",
        ),
        "start_next.confirm" => Some("{month} शुरू करें"),
        "banner.started" => Some("{month} अब खुला है।"),
        "settings.appearance" => Some("दिखावट"),
        "settings.appearance_help" => Some("लाइट, डार्क, या Windows का अनुसरण करने के लिए ऑटो।"),
        "theme.light" => Some("लाइट"),
        "theme.dark" => Some("डार्क"),
        "theme.auto" => Some("ऑटो"),
        "app.settings" => Some("सेटिंग्स"),
        "month.jan" => Some("जनवरी"),
        "month.feb" => Some("फ़रवरी"),
        "month.mar" => Some("मार्च"),
        "month.apr" => Some("अप्रैल"),
        "month.may" => Some("मई"),
        "month.jun" => Some("जून"),
        "month.jul" => Some("जुलाई"),
        "month.aug" => Some("अगस्त"),
        "month.sep" => Some("सितंबर"),
        "month.oct" => Some("अक्टूबर"),
        "month.nov" => Some("नवंबर"),
        "month.dec" => Some("दिसंबर"),
        "month.closed" => Some("बंद"),
        "tooltip.prev_month" => Some("पिछला महीना"),
        "tooltip.next_month" => Some("अगला महीना"),
        "money.title" => Some("कमाई"),
        "money.add" => Some("आय जोड़ें"),
        "money.total" => Some("कुल आय"),
        "income.label" => Some("लेबल"),
        "income.other" => Some("अन्य आय"),
        "income.remove" => Some("आय पंक्ति हटाएँ"),
        "money.quick" => Some("त्वरित जोड़ें"),
        "bills.title" => Some("इस महीने के बिल"),
        "bills.add" => Some("बिल जोड़ें"),
        "bills.empty_title" => Some("अभी कोई बिल नहीं।"),
        "bills.empty_body" => Some("किराया, बिजली, फ़ोन — हर महीने आने वाली हर चीज़ जोड़ें।"),
        "bills.left_to_pay" => Some("बाकी भुगतान"),
        "bills.total" => Some("कुल बिल"),
        "bills.paid_helper" => Some(
            "बिल पर भुगतान हो गया का निशान लगाने से सिर्फ़ बाकी भुगतान का हिसाब रहता है। इससे आपका खर्च करने के लिए उपलब्ध पैसा नहीं बदलता।",
        ),
        "bills.share" => Some("आय का {share}"),
        "bills.due" => Some("देय {date}"),
        "bills.paid" => Some("भुगतान हो गया"),
        "bills.paid_on" => Some("{date} को भुगतान हुआ"),
        "bills.no_due" => Some("कोई देय तिथि नहीं"),
        "bills.monthly" => Some("हर महीने"),
        "bills.oneoff" => Some("एक बार"),
        "tooltip.edit_bill" => Some("बिल संपादित करें"),
        "tooltip.delete_bill" => Some("बिल हटाएँ"),
        "purchases.title" => Some("दर्ज खरीदारी"),
        "purchases.empty_title" => Some("अभी कुछ दर्ज नहीं है।"),
        "purchases.empty_body" => Some("कुछ खरीदें, तो उसे यहाँ दर्ज करें ताकि उपलब्ध राशि सही रहे।"),
        "purchases.total" => Some("दर्ज कुल"),
        "tooltip.remove_purchase" => Some("खरीद हटाएँ"),
        "hero.kicker" => Some("इस महीने खर्च के लिए उपलब्ध"),
        "hero.empty_caption" => Some("खर्च के लिए उपलब्ध राशि देखने के लिए नीचे अपनी आय दर्ज करें।"),
        "hero.caption" => Some("{bills} बिल और {savings} बचत अलग रखने के बाद"),
        "hero.caption_purchases" => Some(", और दर्ज खरीद में {purchases} खर्च होने के बाद"),
        "hero.over" => Some("{amount} ज़्यादा"),
        "legend.bills" => Some("बिल {pct}"),
        "legend.savings" => Some("बचत {pct}"),
        "legend.purchases" => Some("खरीदारी {pct}"),
        "legend.free" => Some("उपलब्ध {pct}"),
        "guide.bills_within" => Some("बिल {target}% लक्ष्य के भीतर"),
        "guide.bills_over" => Some("बिल {target}% लक्ष्य से {points} अंक ऊपर"),
        "guide.savings_on" => Some("बचत {target}% लक्ष्य पर"),
        "guide.savings_below" => Some("बचत {target}% लक्ष्य से {points} अंक नीचे"),
        "guide.tooltip" => Some(
            "यह शुरुआत है, नियम नहीं: बिल आय के 50% या उससे कम रखें और 20% बचाएँ। खर्च के लिए उपलब्ध राशि में खाना, आवागमन, मनोरंजन और अन्य खरीदारी आती है। लक्ष्य सेटिंग्स में बदलें।",
        ),
        "hero.set_aside" => Some("अलग रखें"),
        "hero.of_income" => Some("आय का"),
        "hero.set_aside_readonly" => Some("आय का {rate}% अलग रखें"),
        "tooltip.decrease_rate" => Some("बचत दर घटाएँ"),
        "tooltip.increase_rate" => Some("बचत दर बढ़ाएँ"),
        "closed.notice" => Some("यह महीना बंद है और केवल पढ़ने के लिए है।"),
        "closed.back" => Some("{month} पर वापस जाएँ"),
        "check.kicker" => Some("क्या यह खरीद सकते हैं?"),
        "check.subtitle" => Some("इस महीने की बची राशि के सामने एक खरीद जाँचें।"),
        "check.what" => Some("क्या खरीदना है? (वैकल्पिक)"),
        "check.hint" => Some("डिशवॉशर"),
        "check.amount" => Some("राशि"),
        "check.neutral_headline" => Some("क्या यह खरीद सकते हैं?"),
        "check.neutral_prompt" => Some("इस महीने की बची राशि से तुलना करने के लिए राशि दर्ज करें।"),
        "check.needs_income_headline" => Some("पहले अपनी आय जोड़ें"),
        "check.needs_income_body" => Some("पहले इस महीने की आय जोड़ें, फिर पता चल जाएगा।"),
        "check.yes_headline" => Some("हाँ, यह खरीद सकते हैं।"),
        "check.yes_body" => Some("{amount} के बाद भी इस महीने {remaining} उपलब्ध रहेगा।"),
        "check.no_headline" => Some("इस महीने नहीं।"),
        "check.no_body" => Some("{shortfall} की कमी है। {free} उपलब्ध है और इसकी कीमत {amount} है।"),
        "check.over_headline" => Some("अभी नहीं।"),
        "check.over_body" => Some(
            "बिल और बचत के बाद आपका खर्च पहले ही {over} अधिक है। इसे खरीदने पर {shortfall} की कमी होगी।",
        ),
        "check.record" => Some("खरीद दर्ज करें"),
        "purchase.default" => Some("खरीद"),
        "settings.title" => Some("सेटिंग्स"),
        "settings.currency" => Some("मुद्रा चिह्न"),
        "settings.currency_help" => Some("1–3 अक्षर। हर जगह इस्तेमाल होता है जहाँ राशि दिखाई जाती है।"),
        "settings.currency_error" => Some("1–3 अक्षर इस्तेमाल करें, जैसे €।"),
        "settings.language" => Some("भाषा"),
        "settings.language_help" => {
            Some("ऐप का टेक्स्ट और त्वरित लेबल सुझाव बदलता है। आपके पहले से लिखे नाम वैसे ही रहते हैं।")
        }
        "settings.bills_target" => Some("बिल लक्ष्य (आय का %)"),
        "settings.savings_target" => Some("बचत लक्ष्य (आय का %)"),
        "settings.targets_help" => {
            Some("लक्ष्य इस महीने और आगे के महीनों पर लागू होते हैं। पिछले महीने अपने लक्ष्य रखते हैं।")
        }
        "settings.guide_help" => Some(
            "यह शुरुआत है, नियम नहीं: बिल 50% या उससे कम और बचत 20%। खर्च के लिए उपलब्ध राशि में खाना, आवागमन, मनोरंजन और अन्य खरीदारी आती है।",
        ),
        "settings.targets_error" => Some("बिल और बचत लक्ष्य मिलकर 100% से ज़्यादा नहीं हो सकते।"),
        "settings.data_at" => Some("आपका डेटा यहाँ सेव होता है"),
        "common.cancel" => Some("रद्द करें"),
        "common.save" => Some("बदलाव सेव करें"),
        "common.delete" => Some("हटाएँ"),
        "common.amount" => Some("राशि"),
        "bill.add_title" => Some("बिल जोड़ें"),
        "bill.edit_title" => Some("बिल संपादित करें"),
        "bill.name" => Some("नाम"),
        "bill.name_hint" => Some("जैसे किराया"),
        "bill.due" => Some("देय दिन (वैकल्पिक)"),
        "bill.due_hint" => Some("जैसे 5"),
        "bill.repeats" => Some("हर महीने दोहराता है"),
        "bill.repeats_help" => Some(
            "हर नए महीने में कॉपी होता है। बदलाव यहाँ लागू होते हैं और आगे के महीनों के लिए डिफ़ॉल्ट बन जाते हैं।",
        ),
        "bill.oneoff_help" => Some("सिर्फ़ इस महीने।"),
        "bill.name_error" => Some("इस बिल को एक नाम दें (1–40 अक्षर)।"),
        "bill.due_error" => Some("1 से 31 तक का दिन दर्ज करें, या खाली छोड़ दें।"),
        "bill.common_bills" => Some("आम बिल"),
        "delete.title" => Some("बिल हटाएँ?"),
        "delete.repeat_body" => Some(
            "'{name}' हटाएँ? यह इस महीने से हट जाएगा और आगे के महीनों में नहीं दिखेगा। पिछले महीने अपनी प्रति रखते हैं।",
        ),
        "delete.oneoff_body" => Some("इस महीने से '{name}' हटाएँ?"),
        "banner.rollover" => {
            Some("नया महीना शुरू हो गया है। मैंने आपकी आय और आवर्ती बिल {month} में कॉपी कर दिए हैं।")
        }
        "banner.recovered" => {
            Some("आपकी नवीनतम सेव गायब थी या पढ़ी नहीं जा सकी, इसलिए मैंने पिछली प्रति बहाल कर दी।")
        }
        "banner.save_error" => Some("आपके नवीनतम बदलाव सेव नहीं हो सके: {error}"),
        "err.amount_empty" => Some("राशि दर्ज करें।"),
        "err.amount_zero" => Some("0 से ज़्यादा राशि दर्ज करें।"),
        "err.amount_decimals" => Some("ज़्यादा से ज़्यादा 2 दशमलव स्थान रखें।"),
        "err.amount_large" => Some("यह राशि बहुत बड़ी है।"),
        "err.amount_invalid" => Some("520 या 520.50 जैसी संख्या दर्ज करें।"),
        "err.percent_invalid" => Some("0 से 100 तक की पूर्ण संख्या दर्ज करें।"),
        "err.income_label" => Some("1–40 अक्षर इस्तेमाल करें।"),
        _ => None,
    }
}

fn id(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("Tandai sudah dibayar"),
        "web.mark_unpaid" => Some("Tandai belum dibayar"),
        "web.back" => Some("Kembali ke bulan ini"),
        "month.start_next" => Some("Mulai bulan berikutnya"),
        "month.start_next_tooltip" => Some("Tutup {current} dan mulai {next}"),
        "start_next.title" => Some("Mulai {month}?"),
        "start_next.body" => Some(
            "{current} akan ditutup dan menjadi hanya-baca. Pemasukan, tagihan berulang (semua belum dibayar), tingkat tabungan, dan target Anda dibawa ke {month}. Tagihan sekali dan pembelian tercatat tetap di {current}.",
        ),
        "start_next.confirm" => Some("Mulai {month}"),
        "banner.started" => Some("{month} sekarang terbuka."),
        "settings.appearance" => Some("Tampilan"),
        "settings.appearance_help" => Some("Terang, Gelap, atau Otomatis mengikuti Windows."),
        "theme.light" => Some("Terang"),
        "theme.dark" => Some("Gelap"),
        "theme.auto" => Some("Otomatis"),
        "app.settings" => Some("Pengaturan"),
        "month.jan" => Some("Januari"),
        "month.feb" => Some("Februari"),
        "month.mar" => Some("Maret"),
        "month.apr" => Some("April"),
        "month.may" => Some("Mei"),
        "month.jun" => Some("Juni"),
        "month.jul" => Some("Juli"),
        "month.aug" => Some("Agustus"),
        "month.sep" => Some("September"),
        "month.oct" => Some("Oktober"),
        "month.nov" => Some("November"),
        "month.dec" => Some("Desember"),
        "month.closed" => Some("Ditutup"),
        "tooltip.prev_month" => Some("Bulan sebelumnya"),
        "tooltip.next_month" => Some("Bulan berikutnya"),
        "money.title" => Some("UANG MASUK"),
        "money.add" => Some("Tambah pemasukan"),
        "money.total" => Some("Total pemasukan"),
        "income.label" => Some("Label"),
        "income.other" => Some("Pemasukan lain"),
        "income.remove" => Some("Hapus baris pemasukan"),
        "money.quick" => Some("Tambah cepat"),
        "bills.title" => Some("TAGIHAN BULAN INI"),
        "bills.add" => Some("Tambah tagihan"),
        "bills.empty_title" => Some("Belum ada tagihan."),
        "bills.empty_body" => {
            Some("Tambahkan sewa, listrik, telepon — apa pun yang muncul setiap bulan.")
        }
        "bills.left_to_pay" => Some("Sisa yang harus dibayar"),
        "bills.total" => Some("Total tagihan"),
        "bills.paid_helper" => Some(
            "Menandai tagihan sebagai lunas hanya melacak apa yang masih harus keluar. Ini tidak mengubah uang bebas Anda.",
        ),
        "bills.share" => Some("{share} dari pemasukan"),
        "bills.due" => Some("Jatuh tempo {date}"),
        "bills.paid" => Some("Lunas"),
        "bills.paid_on" => Some("Lunas {date}"),
        "bills.no_due" => Some("Tanpa tanggal jatuh tempo"),
        "bills.monthly" => Some("Bulanan"),
        "bills.oneoff" => Some("Sekali saja"),
        "tooltip.edit_bill" => Some("Ubah tagihan"),
        "tooltip.delete_bill" => Some("Hapus tagihan"),
        "purchases.title" => Some("PEMBELIAN TERCATAT"),
        "purchases.empty_title" => Some("Belum ada yang dicatat."),
        "purchases.empty_body" => {
            Some("Saat membeli sesuatu, catat di sini agar angka bebas tetap akurat.")
        }
        "purchases.total" => Some("Total tercatat"),
        "tooltip.remove_purchase" => Some("Hapus pembelian"),
        "hero.kicker" => Some("BEBAS DIBELANJAKAN BULAN INI"),
        "hero.empty_caption" => {
            Some("Masukkan pemasukan Anda di bawah untuk melihat berapa yang bebas dibelanjakan.")
        }
        "hero.caption" => Some("setelah {bills} untuk tagihan dan {savings} disisihkan"),
        "hero.caption_purchases" => Some(", dan {purchases} untuk pembelian tercatat"),
        "hero.over" => Some("Kelebihan {amount}"),
        "legend.bills" => Some("Tagihan {pct}"),
        "legend.savings" => Some("Tabungan {pct}"),
        "legend.purchases" => Some("Pembelian {pct}"),
        "legend.free" => Some("Bebas {pct}"),
        "guide.bills_within" => Some("Tagihan dalam target {target}%"),
        "guide.bills_over" => Some("Tagihan {points} poin di atas target {target}%"),
        "guide.savings_on" => Some("Tabungan sesuai target {target}%"),
        "guide.savings_below" => Some("Tabungan {points} poin di bawah target {target}%"),
        "guide.tooltip" => Some(
            "Ini titik awal, bukan aturan: jaga tagihan di 50% pemasukan atau kurang dan sisihkan 20%. Uang bebas dibelanjakan mencakup makanan, transportasi, hiburan, dan pembelian lain. Ubah target di Pengaturan.",
        ),
        "hero.set_aside" => Some("Sisihkan"),
        "hero.of_income" => Some("dari pemasukan"),
        "hero.set_aside_readonly" => Some("Sisihkan {rate}% dari pemasukan"),
        "tooltip.decrease_rate" => Some("Turunkan persentase tabungan"),
        "tooltip.increase_rate" => Some("Naikkan persentase tabungan"),
        "closed.notice" => Some("Bulan ini sudah ditutup dan hanya bisa dibaca."),
        "closed.back" => Some("Kembali ke {month}"),
        "check.kicker" => Some("BISAKAH SAYA MEMBAYAR INI?"),
        "check.subtitle" => Some("Uji pembelian terhadap sisa bulan ini."),
        "check.what" => Some("Apa itu? (opsional)"),
        "check.hint" => Some("Mesin pencuci piring"),
        "check.amount" => Some("Jumlah"),
        "check.neutral_headline" => Some("Bisakah saya membayar ini?"),
        "check.neutral_prompt" => Some("Masukkan jumlah untuk mengujinya terhadap sisa bulan ini."),
        "check.needs_income_headline" => Some("Tambahkan pemasukan dulu"),
        "check.needs_income_body" => {
            Some("Tambahkan pemasukan bulan ini dulu, nanti saya beri tahu.")
        }
        "check.yes_headline" => Some("Ya, Anda bisa membayar ini."),
        "check.yes_body" => Some("Setelah {amount}, Anda masih punya {remaining} bebas bulan ini."),
        "check.no_headline" => Some("Tidak bulan ini."),
        "check.no_body" => {
            Some("Anda kurang {shortfall}. Yang bebas {free} dan ini seharga {amount}.")
        }
        "check.over_headline" => Some("Jangan sekarang."),
        "check.over_body" => Some(
            "Anda sudah kelebihan {over} setelah tagihan dan tabungan. Ini akan membuat Anda kurang {shortfall}.",
        ),
        "check.record" => Some("Catat pembelian"),
        "purchase.default" => Some("Pembelian"),
        "settings.title" => Some("Pengaturan"),
        "settings.currency" => Some("Simbol mata uang"),
        "settings.currency_help" => {
            Some("1–3 karakter. Dipakai di semua tempat jumlah ditampilkan.")
        }
        "settings.currency_error" => Some("Gunakan 1–3 karakter, mis. €."),
        "settings.language" => Some("Bahasa"),
        "settings.language_help" => Some(
            "Mengubah teks aplikasi dan saran label cepat. Nama yang sudah Anda ketik tetap seperti adanya.",
        ),
        "settings.bills_target" => Some("Target tagihan (% dari pemasukan)"),
        "settings.savings_target" => Some("Target tabungan (% dari pemasukan)"),
        "settings.targets_help" => Some(
            "Target berlaku untuk bulan ini dan bulan-bulan berikutnya. Bulan yang sudah lewat tetap memakai targetnya sendiri.",
        ),
        "settings.guide_help" => Some(
            "Titik awal, bukan aturan: tagihan 50% atau kurang dan tabungan 20%. Uang bebas dibelanjakan mencakup makanan, transportasi, hiburan, dan pembelian lain.",
        ),
        "settings.targets_error" => {
            Some("Target tagihan dan tabungan tidak bisa berjumlah lebih dari 100%.")
        }
        "settings.data_at" => Some("Data Anda disimpan di"),
        "common.cancel" => Some("Batal"),
        "common.save" => Some("Simpan perubahan"),
        "common.delete" => Some("Hapus"),
        "common.amount" => Some("Jumlah"),
        "bill.add_title" => Some("Tambah tagihan"),
        "bill.edit_title" => Some("Ubah tagihan"),
        "bill.name" => Some("Nama"),
        "bill.name_hint" => Some("mis. Sewa"),
        "bill.due" => Some("Hari jatuh tempo (opsional)"),
        "bill.due_hint" => Some("mis. 5"),
        "bill.repeats" => Some("Berulang setiap bulan"),
        "bill.repeats_help" => Some(
            "Disalin ke setiap bulan baru. Perubahan berlaku di sini dan menjadi default untuk bulan-bulan berikutnya.",
        ),
        "bill.oneoff_help" => Some("Hanya bulan ini."),
        "bill.name_error" => Some("Beri nama tagihan ini (1–40 karakter)."),
        "bill.due_error" => Some("Masukkan hari 1 sampai 31, atau biarkan kosong."),
        "bill.common_bills" => Some("Tagihan umum"),
        "delete.title" => Some("Hapus tagihan?"),
        "delete.repeat_body" => Some(
            "Hapus '{name}'? Tagihan ini akan dihapus dari bulan ini dan tidak muncul di bulan-bulan berikutnya. Bulan yang sudah lewat tetap menyimpan salinannya.",
        ),
        "delete.oneoff_body" => Some("Hapus '{name}' dari bulan ini?"),
        "banner.rollover" => Some(
            "Bulan baru sudah dimulai. Saya sudah menyalin pemasukan dan tagihan berulang Anda ke {month}.",
        ),
        "banner.recovered" => Some(
            "Simpanan terbaru Anda hilang atau tidak bisa dibaca, jadi saya memulihkan salinan sebelumnya.",
        ),
        "banner.save_error" => Some("Tidak bisa menyimpan perubahan terbaru Anda: {error}"),
        "err.amount_empty" => Some("Masukkan jumlah."),
        "err.amount_zero" => Some("Masukkan jumlah di atas 0."),
        "err.amount_decimals" => Some("Gunakan paling banyak 2 angka desimal."),
        "err.amount_large" => Some("Jumlah itu terlalu besar."),
        "err.amount_invalid" => Some("Gunakan angka seperti 520 atau 520,50."),
        "err.percent_invalid" => Some("Gunakan bilangan bulat dari 0 sampai 100."),
        "err.income_label" => Some("Gunakan 1–40 karakter."),
        _ => None,
    }
}

fn ru(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("Отметить оплаченным"),
        "web.mark_unpaid" => Some("Отметить неоплаченным"),
        "web.back" => Some("Вернуться к этому месяцу"),
        "month.start_next" => Some("Начать следующий месяц"),
        "month.start_next_tooltip" => Some("Закрыть {current} и начать {next}"),
        "start_next.title" => Some("Начать {month}?"),
        "start_next.body" => Some(
            "{current} будет закрыт и станет доступен только для чтения. Ваши доходы, регулярные счета (все неоплаченные), норма сбережений и цели переносятся в {month}. Разовые счета и учтённые покупки остаются в {current}.",
        ),
        "start_next.confirm" => Some("Начать {month}"),
        "banner.started" => Some("{month} теперь открыт."),
        "settings.appearance" => Some("Оформление"),
        "settings.appearance_help" => Some("Светлая, тёмная или авто — как в Windows."),
        "theme.light" => Some("Светлая"),
        "theme.dark" => Some("Тёмная"),
        "theme.auto" => Some("Авто"),
        "app.settings" => Some("Настройки"),
        "month.jan" => Some("Январь"),
        "month.feb" => Some("Февраль"),
        "month.mar" => Some("Март"),
        "month.apr" => Some("Апрель"),
        "month.may" => Some("Май"),
        "month.jun" => Some("Июнь"),
        "month.jul" => Some("Июль"),
        "month.aug" => Some("Август"),
        "month.sep" => Some("Сентябрь"),
        "month.oct" => Some("Октябрь"),
        "month.nov" => Some("Ноябрь"),
        "month.dec" => Some("Декабрь"),
        "month.closed" => Some("Закрыт"),
        "tooltip.prev_month" => Some("Предыдущий месяц"),
        "tooltip.next_month" => Some("Следующий месяц"),
        "money.title" => Some("ПОСТУПЛЕНИЯ"),
        "money.add" => Some("Добавить доход"),
        "money.total" => Some("Всего доходов"),
        "income.label" => Some("Название"),
        "income.other" => Some("Другой доход"),
        "income.remove" => Some("Удалить строку дохода"),
        "money.quick" => Some("Быстрое добавление"),
        "bills.title" => Some("СЧЕТА В ЭТОМ МЕСЯЦЕ"),
        "bills.add" => Some("Добавить счёт"),
        "bills.empty_title" => Some("Счетов пока нет."),
        "bills.empty_body" => {
            Some("Добавьте аренду, электричество, телефон — всё, что повторяется каждый месяц.")
        }
        "bills.left_to_pay" => Some("Осталось оплатить"),
        "bills.total" => Some("Всего по счетам"),
        "bills.paid_helper" => Some(
            "Отметка «оплачено» только показывает, сколько ещё осталось внести. Свободная сумма для расходов от этого не меняется.",
        ),
        "bills.share" => Some("{share} дохода"),
        "bills.due" => Some("Оплатить до {date}"),
        "bills.paid" => Some("Оплачено"),
        "bills.paid_on" => Some("Оплачено {date}"),
        "bills.no_due" => Some("Без срока оплаты"),
        "bills.monthly" => Some("Ежемесячно"),
        "bills.oneoff" => Some("Разово"),
        "tooltip.edit_bill" => Some("Изменить счёт"),
        "tooltip.delete_bill" => Some("Удалить счёт"),
        "purchases.title" => Some("УЧТЁННЫЕ ПОКУПКИ"),
        "purchases.empty_title" => Some("Пока ничего не учтено."),
        "purchases.empty_body" => Some(
            "Когда что-то покупаете, записывайте сюда, чтобы свободная сумма оставалась точной.",
        ),
        "purchases.total" => Some("Учтено всего"),
        "tooltip.remove_purchase" => Some("Удалить покупку"),
        "hero.kicker" => Some("СВОБОДНО ПОТРАТИТЬ В ЭТОМ МЕСЯЦЕ"),
        "hero.empty_caption" => {
            Some("Введите доход ниже, чтобы увидеть, сколько свободно для расходов.")
        }
        "hero.caption" => Some("за вычетом {bills} на счета и {savings} отложенных"),
        "hero.caption_purchases" => Some(", а также {purchases} на учтённые покупки"),
        "hero.over" => Some("Перерасход на {amount}"),
        "legend.bills" => Some("Счета {pct}"),
        "legend.savings" => Some("Накопления {pct}"),
        "legend.purchases" => Some("Покупки {pct}"),
        "legend.free" => Some("Свободно {pct}"),
        "guide.bills_within" => Some("Счета в пределах цели {target}%"),
        "guide.bills_over" => Some("Счета выше цели {target}% на {points} п.п."),
        "guide.savings_on" => Some("Накопления на уровне цели {target}%"),
        "guide.savings_below" => Some("Накопления ниже цели {target}% на {points} п.п."),
        "guide.tooltip" => Some(
            "Это ориентир, а не правило: счета — не больше 50% дохода, накопления — 20%. Свободные деньги покрывают еду, транспорт, развлечения и другие покупки. Цели можно изменить в настройках.",
        ),
        "hero.set_aside" => Some("Отложить"),
        "hero.of_income" => Some("от дохода"),
        "hero.set_aside_readonly" => Some("Отложить {rate}% дохода"),
        "tooltip.decrease_rate" => Some("Уменьшить долю накоплений"),
        "tooltip.increase_rate" => Some("Увеличить долю накоплений"),
        "closed.notice" => Some("Этот месяц закрыт, доступен только просмотр."),
        "closed.back" => Some("Вернуться в {month}"),
        "check.kicker" => Some("МОГУ ЛИ Я ЭТО КУПИТЬ?"),
        "check.subtitle" => Some("Проверьте покупку на остаток этого месяца."),
        "check.what" => Some("Что это? (необязательно)"),
        "check.hint" => Some("Посудомоечная машина"),
        "check.amount" => Some("Сумма"),
        "check.neutral_headline" => Some("Могу ли я это купить?"),
        "check.neutral_prompt" => {
            Some("Введите сумму, чтобы проверить её на остаток этого месяца.")
        }
        "check.needs_income_headline" => Some("Сначала добавьте доход"),
        "check.needs_income_body" => Some("Сначала добавьте доход за этот месяц, и я скажу."),
        "check.yes_headline" => Some("Да, вы можете это купить."),
        "check.yes_body" => {
            Some("После покупки на {amount} у вас останется {remaining} свободных в этом месяце.")
        }
        "check.no_headline" => Some("В этом месяце — нет."),
        "check.no_body" => Some("Не хватает {shortfall}. Свободно {free}, а это стоит {amount}."),
        "check.over_headline" => Some("Сейчас — нет."),
        "check.over_body" => Some(
            "После счетов и накоплений у вас уже перерасход на {over}. С этой покупкой не хватит {shortfall}.",
        ),
        "check.record" => Some("Записать покупку"),
        "purchase.default" => Some("Покупка"),
        "settings.title" => Some("Настройки"),
        "settings.currency" => Some("Символ валюты"),
        "settings.currency_help" => {
            Some("От 1 до 3 символов. Используется везде, где показаны суммы.")
        }
        "settings.currency_error" => Some("Используйте 1–3 символа, например €."),
        "settings.language" => Some("Язык"),
        "settings.language_help" => Some(
            "Меняет текст приложения и быстрые подсказки для названий. Уже введённые названия остаются как есть.",
        ),
        "settings.bills_target" => Some("Цель по счетам (% дохода)"),
        "settings.savings_target" => Some("Цель по накоплениям (% дохода)"),
        "settings.targets_help" => {
            Some("Цели действуют для этого и будущих месяцев. У прошлых месяцев остаются свои.")
        }
        "settings.guide_help" => Some(
            "Это ориентир, а не правило: счета — не больше 50%, накопления — 20%. Свободные деньги покрывают еду, транспорт, развлечения и другие покупки.",
        ),
        "settings.targets_error" => {
            Some("Цели по счетам и накоплениям в сумме не могут превышать 100%.")
        }
        "settings.data_at" => Some("Ваши данные сохраняются в"),
        "common.cancel" => Some("Отмена"),
        "common.save" => Some("Сохранить изменения"),
        "common.delete" => Some("Удалить"),
        "common.amount" => Some("Сумма"),
        "bill.add_title" => Some("Добавить счёт"),
        "bill.edit_title" => Some("Изменить счёт"),
        "bill.name" => Some("Название"),
        "bill.name_hint" => Some("например, Аренда"),
        "bill.due" => Some("День оплаты (необязательно)"),
        "bill.due_hint" => Some("например, 5"),
        "bill.repeats" => Some("Повторяется каждый месяц"),
        "bill.repeats_help" => Some(
            "Копируется в каждый новый месяц. Изменения действуют здесь и становятся значением по умолчанию для будущих месяцев.",
        ),
        "bill.oneoff_help" => Some("Только в этом месяце."),
        "bill.name_error" => Some("Дайте этому счёту название (1–40 символов)."),
        "bill.due_error" => Some("Укажите день от 1 до 31 или оставьте поле пустым."),
        "bill.common_bills" => Some("Частые счета"),
        "delete.title" => Some("Удалить счёт?"),
        "delete.repeat_body" => Some(
            "Удалить «{name}»? Он исчезнет из этого месяца и не появится в будущих. В прошлых месяцах копия останется.",
        ),
        "delete.oneoff_body" => Some("Удалить «{name}» из этого месяца?"),
        "banner.rollover" => {
            Some("Начался новый месяц. Ваши доходы и регулярные счета скопированы в {month}.")
        }
        "banner.recovered" => Some(
            "Последнее сохранение отсутствовало или не читалось, поэтому я восстановил предыдущую копию.",
        ),
        "banner.save_error" => Some("Не удалось сохранить последние изменения: {error}"),
        "err.amount_empty" => Some("Введите сумму."),
        "err.amount_zero" => Some("Введите сумму больше 0."),
        "err.amount_decimals" => Some("Используйте не более 2 знаков после запятой."),
        "err.amount_large" => Some("Слишком большая сумма."),
        "err.amount_invalid" => Some("Используйте число вроде 520 или 520,50."),
        "err.percent_invalid" => Some("Используйте целое число от 0 до 100."),
        "err.income_label" => Some("Используйте от 1 до 40 символов."),
        _ => None,
    }
}

fn pt(key: &str) -> Option<&'static str> {
    match key {
        "web.mark_paid" => Some("Marcar como paga"),
        "web.mark_unpaid" => Some("Marcar como não paga"),
        "web.back" => Some("Voltar para este mês"),
        "month.start_next" => Some("Iniciar o próximo mês"),
        "month.start_next_tooltip" => Some("Fechar {current} e iniciar {next}"),
        "start_next.title" => Some("Iniciar {month}?"),
        "start_next.body" => Some(
            "{current} será fechado e ficará somente para leitura. Sua renda, contas recorrentes (todas não pagas), taxa de poupança e metas passam para {month}. Contas pontuais e compras registradas ficam em {current}.",
        ),
        "start_next.confirm" => Some("Iniciar {month}"),
        "banner.started" => Some("{month} agora está aberto."),
        "settings.appearance" => Some("Aparência"),
        "settings.appearance_help" => Some("Claro, Escuro ou Automático para seguir o Windows."),
        "theme.light" => Some("Claro"),
        "theme.dark" => Some("Escuro"),
        "theme.auto" => Some("Automático"),
        "app.settings" => Some("Configurações"),
        "month.jan" => Some("janeiro"),
        "month.feb" => Some("fevereiro"),
        "month.mar" => Some("março"),
        "month.apr" => Some("abril"),
        "month.may" => Some("maio"),
        "month.jun" => Some("junho"),
        "month.jul" => Some("julho"),
        "month.aug" => Some("agosto"),
        "month.sep" => Some("setembro"),
        "month.oct" => Some("outubro"),
        "month.nov" => Some("novembro"),
        "month.dec" => Some("dezembro"),
        "month.closed" => Some("Fechado"),
        "tooltip.prev_month" => Some("Mês anterior"),
        "tooltip.next_month" => Some("Próximo mês"),
        "money.title" => Some("DINHEIRO QUE ENTRA"),
        "money.add" => Some("Adicionar renda"),
        "money.total" => Some("Total de entradas"),
        "income.label" => Some("Rótulo"),
        "income.other" => Some("Outras receitas"),
        "income.remove" => Some("Remover linha de renda"),
        "money.quick" => Some("Adição rápida"),
        "bills.title" => Some("CONTAS DESTE MÊS"),
        "bills.add" => Some("Adicionar conta"),
        "bills.empty_title" => Some("Ainda não há contas."),
        "bills.empty_body" => {
            Some("Adicione aluguel, luz, telefone — tudo o que aparece todo mês.")
        }
        "bills.left_to_pay" => Some("Falta pagar"),
        "bills.total" => Some("Total de contas"),
        "bills.paid_helper" => Some(
            "Marcar uma conta como paga só acompanha o que ainda vai sair. Isso não muda o valor livre para gastar.",
        ),
        "bills.share" => Some("{share} da renda"),
        "bills.due" => Some("Vence em {date}"),
        "bills.paid" => Some("Paga"),
        "bills.paid_on" => Some("Paga em {date}"),
        "bills.no_due" => Some("Sem vencimento"),
        "bills.monthly" => Some("Mensal"),
        "bills.oneoff" => Some("Avulsa"),
        "tooltip.edit_bill" => Some("Editar conta"),
        "tooltip.delete_bill" => Some("Excluir conta"),
        "purchases.title" => Some("COMPRAS REGISTRADAS"),
        "purchases.empty_title" => Some("Nada registrado ainda."),
        "purchases.empty_body" => {
            Some("Quando comprar algo, registre aqui para manter o valor livre certo.")
        }
        "purchases.total" => Some("Total registrado"),
        "tooltip.remove_purchase" => Some("Remover compra"),
        "hero.kicker" => Some("LIVRE PARA GASTAR NESTE MÊS"),
        "hero.empty_caption" => {
            Some("Informe sua renda abaixo para ver quanto está livre para gastar.")
        }
        "hero.caption" => Some("depois de {bills} em contas e {savings} guardados"),
        "hero.caption_purchases" => Some(", e {purchases} em compras registradas"),
        "hero.over" => Some("Excedido em {amount}"),
        "legend.bills" => Some("Contas {pct}"),
        "legend.savings" => Some("Poupança {pct}"),
        "legend.purchases" => Some("Compras {pct}"),
        "legend.free" => Some("Livre {pct}"),
        "guide.bills_within" => Some("Contas dentro da meta de {target}%"),
        "guide.bills_over" => Some("Contas {points} pts acima da meta de {target}%"),
        "guide.savings_on" => Some("Poupança na meta de {target}%"),
        "guide.savings_below" => Some("Poupança {points} pts abaixo da meta de {target}%"),
        "guide.tooltip" => Some(
            "É um ponto de partida, não uma regra: mantenha as contas em até 50% da renda e guarde 20%. O livre para gastar cobre comida, transporte, lazer e outras compras. Altere as metas em Configurações.",
        ),
        "hero.set_aside" => Some("Guardar"),
        "hero.of_income" => Some("da renda"),
        "hero.set_aside_readonly" => Some("Guardar {rate}% da renda"),
        "tooltip.decrease_rate" => Some("Diminuir o percentual de poupança"),
        "tooltip.increase_rate" => Some("Aumentar o percentual de poupança"),
        "closed.notice" => Some("Este mês está fechado e somente para leitura."),
        "closed.back" => Some("Voltar para {month}"),
        "check.kicker" => Some("POSSO PAGAR ISSO?"),
        "check.subtitle" => Some("Teste uma compra com o que ainda resta neste mês."),
        "check.what" => Some("O que é? (opcional)"),
        "check.hint" => Some("Lava-louças"),
        "check.amount" => Some("Valor"),
        "check.neutral_headline" => Some("Posso pagar isso?"),
        "check.neutral_prompt" => Some("Digite um valor para testar com o que resta neste mês."),
        "check.needs_income_headline" => Some("Adicione sua renda primeiro"),
        "check.needs_income_body" => Some("Adicione a renda deste mês primeiro, aí eu digo."),
        "check.yes_headline" => Some("Sim, você pode pagar isso."),
        "check.yes_body" => {
            Some("Depois de {amount}, ainda restariam {remaining} livres neste mês.")
        }
        "check.no_headline" => Some("Não neste mês."),
        "check.no_body" => Some("Faltam {shortfall}. Estão livres {free} e isso custa {amount}."),
        "check.over_headline" => Some("Agora não."),
        "check.over_body" => Some(
            "Você já ultrapassou em {over} depois das contas e da poupança. Com isso, faltariam {shortfall}.",
        ),
        "check.record" => Some("Registrar compra"),
        "purchase.default" => Some("Compra"),
        "settings.title" => Some("Configurações"),
        "settings.currency" => Some("Símbolo da moeda"),
        "settings.currency_help" => {
            Some("De 1 a 3 caracteres. Usado em todos os lugares onde valores aparecem.")
        }
        "settings.currency_error" => Some("Use de 1 a 3 caracteres, ex.: €."),
        "settings.language" => Some("Idioma"),
        "settings.language_help" => Some(
            "Muda o texto do app e as sugestões rápidas de rótulos. Os nomes que você já digitou continuam iguais.",
        ),
        "settings.bills_target" => Some("Meta de contas (% da renda)"),
        "settings.savings_target" => Some("Meta de poupança (% da renda)"),
        "settings.targets_help" => {
            Some("As metas valem para este mês e os próximos. Os meses anteriores mantêm as suas.")
        }
        "settings.guide_help" => Some(
            "Um ponto de partida, não uma regra: contas em até 50% e poupança em 20%. O livre para gastar cobre comida, transporte, lazer e outras compras.",
        ),
        "settings.targets_error" => {
            Some("As metas de contas e poupança não podem somar mais de 100%.")
        }
        "settings.data_at" => Some("Seus dados são salvos em"),
        "common.cancel" => Some("Cancelar"),
        "common.save" => Some("Salvar alterações"),
        "common.delete" => Some("Excluir"),
        "common.amount" => Some("Valor"),
        "bill.add_title" => Some("Adicionar conta"),
        "bill.edit_title" => Some("Editar conta"),
        "bill.name" => Some("Nome"),
        "bill.name_hint" => Some("ex.: Aluguel"),
        "bill.due" => Some("Dia de vencimento (opcional)"),
        "bill.due_hint" => Some("ex.: 5"),
        "bill.repeats" => Some("Repete todo mês"),
        "bill.repeats_help" => Some(
            "Copiada para cada novo mês. As alterações valem aqui e viram o padrão para os próximos meses.",
        ),
        "bill.oneoff_help" => Some("Somente neste mês."),
        "bill.name_error" => Some("Dê um nome a esta conta (1–40 caracteres)."),
        "bill.due_error" => Some("Informe um dia de 1 a 31 ou deixe em branco."),
        "bill.common_bills" => Some("Contas comuns"),
        "delete.title" => Some("Excluir conta?"),
        "delete.repeat_body" => Some(
            "Excluir '{name}'? Ela será removida deste mês e não aparecerá nos próximos. Os meses anteriores mantêm a cópia.",
        ),
        "delete.oneoff_body" => Some("Excluir '{name}' deste mês?"),
        "banner.rollover" => {
            Some("Um novo mês começou. Copiei sua renda e suas contas recorrentes para {month}.")
        }
        "banner.recovered" => Some(
            "Seu último salvamento estava ausente ou ilegível, então restaurei a cópia anterior.",
        ),
        "banner.save_error" => Some("Não foi possível salvar suas últimas alterações: {error}"),
        "err.amount_empty" => Some("Informe um valor."),
        "err.amount_zero" => Some("Informe um valor acima de 0."),
        "err.amount_decimals" => Some("Use no máximo 2 casas decimais."),
        "err.amount_large" => Some("Esse valor é grande demais."),
        "err.amount_invalid" => Some("Use um número como 520 ou 520,50."),
        "err.percent_invalid" => Some("Use um número inteiro de 0 a 100."),
        "err.income_label" => Some("Use de 1 a 40 caracteres."),
        _ => None,
    }
}

pub fn income_suggestions(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::English => EN_INCOME,
        Lang::French => FR_INCOME,
        Lang::Spanish => ES_INCOME,
        Lang::German => DE_INCOME,
        Lang::Chinese => ZH_INCOME,
        Lang::Japanese => JA_INCOME,
        Lang::Korean => KO_INCOME,
        Lang::Arabic => AR_INCOME,
        Lang::Hindi => HI_INCOME,
        Lang::Indonesian => ID_INCOME,
        Lang::Russian => RU_INCOME,
        Lang::Portuguese => PT_INCOME,
    }
}

pub fn bill_suggestions(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::English => EN_BILLS,
        Lang::French => FR_BILLS,
        Lang::Spanish => ES_BILLS,
        Lang::German => DE_BILLS,
        Lang::Chinese => ZH_BILLS,
        Lang::Japanese => JA_BILLS,
        Lang::Korean => KO_BILLS,
        Lang::Arabic => AR_BILLS,
        Lang::Hindi => HI_BILLS,
        Lang::Indonesian => ID_BILLS,
        Lang::Russian => RU_BILLS,
        Lang::Portuguese => PT_BILLS,
    }
}

const EN_INCOME: &[&str] = &[
    "Salary",
    "State help",
    "Pension",
    "Rental income",
    "Side income",
    "Other income",
];

const FR_INCOME: &[&str] = &[
    "Salaire",
    "Aides sociales",
    "Pension de retraite",
    "Revenus locatifs",
    "Revenus complémentaires",
    "Autres revenus",
];

const ES_INCOME: &[&str] = &[
    "Salario",
    "Ayudas públicas",
    "Pensión",
    "Ingresos por alquiler",
    "Ingresos extra",
    "Otros ingresos",
];

const DE_INCOME: &[&str] = &[
    "Gehalt",
    "Staatliche Hilfe",
    "Rente",
    "Mieteinnahmen",
    "Nebeneinkünfte",
    "Sonstige Einnahmen",
];

const ZH_INCOME: &[&str] = &[
    "工资",
    "政府补助",
    "养老金",
    "房租收入",
    "兼职收入",
    "其他收入",
];

const JA_INCOME: &[&str] = &[
    "給与",
    "公的支援",
    "年金",
    "家賃収入",
    "副業収入",
    "その他の収入",
];

const KO_INCOME: &[&str] = &[
    "급여",
    "정부 지원금",
    "연금",
    "임대 수입",
    "부업 수입",
    "기타 수입",
];

const AR_INCOME: &[&str] = &[
    "راتب",
    "مساعدات حكومية",
    "معاش تقاعدي",
    "دخل الإيجار",
    "دخل إضافي",
    "دخل آخر",
];

const HI_INCOME: &[&str] = &[
    "वेतन",
    "सरकारी सहायता",
    "पेंशन",
    "किराये की आय",
    "अतिरिक्त आय",
    "अन्य आय",
];

const ID_INCOME: &[&str] = &[
    "Gaji",
    "Bantuan pemerintah",
    "Pensiun",
    "Pendapatan sewa",
    "Penghasilan sampingan",
    "Pendapatan lain",
];

const RU_INCOME: &[&str] = &[
    "Зарплата",
    "Госпомощь",
    "Пенсия",
    "Доход от аренды",
    "Подработка",
    "Прочий доход",
];

const PT_INCOME: &[&str] = &[
    "Salário",
    "Auxílio do governo",
    "Aposentadoria",
    "Renda de aluguel",
    "Renda extra",
    "Outras receitas",
];

const EN_BILLS: &[&str] = &[
    "Rent",
    "Electricity",
    "Water",
    "Internet",
    "Phone",
    "Insurance",
    "Groceries",
    "Transport",
    "Subscriptions",
    "Loan",
    "Childcare",
    "Health",
];

const FR_BILLS: &[&str] = &[
    "Loyer",
    "Électricité",
    "Eau",
    "Internet",
    "Téléphone",
    "Assurance",
    "Courses",
    "Transport",
    "Abonnements",
    "Crédit",
    "Garde d'enfants",
    "Santé",
];

const ES_BILLS: &[&str] = &[
    "Alquiler",
    "Electricidad",
    "Agua",
    "Internet",
    "Teléfono",
    "Seguro",
    "Supermercado",
    "Transporte",
    "Suscripciones",
    "Préstamo",
    "Guardería",
    "Salud",
];

const DE_BILLS: &[&str] = &[
    "Miete",
    "Strom",
    "Wasser",
    "Internet",
    "Telefon",
    "Versicherung",
    "Lebensmittel",
    "Verkehr",
    "Abos",
    "Kredit",
    "Kinderbetreuung",
    "Gesundheit",
];

const ZH_BILLS: &[&str] = &[
    "房租",
    "电费",
    "水费",
    "宽带",
    "话费",
    "保险",
    "食品杂货",
    "交通",
    "订阅",
    "贷款",
    "托儿费",
    "医疗",
];

const JA_BILLS: &[&str] = &[
    "家賃",
    "電気代",
    "水道代",
    "インターネット",
    "携帯電話",
    "保険",
    "食費",
    "交通費",
    "サブスク",
    "ローン",
    "保育費",
    "医療費",
];

const KO_BILLS: &[&str] = &[
    "월세",
    "전기요금",
    "수도요금",
    "인터넷",
    "휴대폰",
    "보험",
    "식료품",
    "교통비",
    "구독",
    "대출",
    "양육비",
    "의료비",
];

const AR_BILLS: &[&str] = &[
    "الإيجار",
    "الكهرباء",
    "الماء",
    "الإنترنت",
    "الهاتف",
    "التأمين",
    "البقالة",
    "المواصلات",
    "الاشتراكات",
    "قرض",
    "رعاية الأطفال",
    "الصحة",
];

const HI_BILLS: &[&str] = &[
    "किराया",
    "बिजली",
    "पानी",
    "इंटरनेट",
    "फ़ोन",
    "बीमा",
    "किराने का सामान",
    "परिवहन",
    "सदस्यताएँ",
    "ऋण",
    "बच्चों की देखभाल",
    "स्वास्थ्य",
];

const ID_BILLS: &[&str] = &[
    "Sewa",
    "Listrik",
    "Air",
    "Internet",
    "Ponsel",
    "Asuransi",
    "Belanja bahan makanan",
    "Transportasi",
    "Langganan",
    "Pinjaman",
    "Biaya penitipan anak",
    "Kesehatan",
];

const RU_BILLS: &[&str] = &[
    "Аренда жилья",
    "Электричество",
    "Вода",
    "Интернет",
    "Телефон",
    "Страховка",
    "Продукты",
    "Транспорт",
    "Подписки",
    "Кредит",
    "Садик",
    "Здоровье",
];

const PT_BILLS: &[&str] = &[
    "Aluguel",
    "Energia elétrica",
    "Água",
    "Internet",
    "Telefone",
    "Seguro",
    "Supermercado",
    "Transporte",
    "Assinaturas",
    "Empréstimo",
    "Creche",
    "Saúde",
];
