// The training examples, made in memory from the catalog compiled into the program.
//
// The generator (main.rs) writes them to data/commands/train.jsonl. `cyore` needs the same
// sentences while it runs: it shows the ones nearest to a request to the language model
// (agent/src/qwen.rs). Making them here means no data file to ship, and they always match the
// catalog this build was compiled with.

use std::collections::HashSet;

use crate::catalog;
use crate::generate::{Example, Outside, generate_dev, generate_test, generate_train};
use crate::random::Rng;
use crate::validate::{prepare, prepare_learned};

/// The default seed of the generator: the same examples as `make commands-data` writes.
const SEED: u64 = 42;

/// Training examples, and each intent's command template by name.
pub type Training = (Vec<Example>, Vec<(String, String)>);

/// Training examples (`per_intent` each) for the catalog and for the tools in `skills` (the text
/// of the owner's skills.txt; "" for none), with each learned form's command template by intent
/// name. Development and test sentences are left out, so scores on them stay honest.
pub fn training(skills: &str, per_intent: usize) -> Result<Training, String> {
    let catalog = catalog::catalog();
    let mut intents = prepare(&catalog).map_err(|e| e.join("; "))?;
    let mut held_out = generate_dev(&intents, catalog.pools, &mut Rng::new(SEED + 2))?;
    held_out.extend(generate_test(
        &intents,
        catalog.pools,
        &mut Rng::new(SEED + 1),
    )?);
    let (tools, _) = crate::learned::parse(skills);
    let (learned, _) = prepare_learned(&tools, catalog.pools, &intents);
    intents.extend(learned);
    let templates = intents
        .iter()
        .filter_map(|i| Some((i.name.to_string(), i.template.as_ref()?.source.clone())))
        .collect();
    let held_values: HashSet<&String> = held_out.iter().flat_map(|e| e.slots.values()).collect();
    let mut imported = imported_examples()?;
    imported.retain(|e| !e.slots.values().any(|v| held_values.contains(v)));
    let refusals = crate::external::refusals()?;
    let examples = generate_train(
        &intents,
        catalog.pools,
        per_intent,
        &held_out,
        &Outside {
            imported: &imported,
            refusals: &refusals.train,
        },
        &mut Rng::new(SEED),
    )?;
    Ok((examples, templates))
}

/// The [train] rows of dataset/external/phrasings.txt as training examples.
pub fn imported_examples() -> Result<Vec<Example>, String> {
    let (train, _check) = crate::external::phrasings()?;
    let intents = crate::imported::command_intents();
    let mut examples = Vec::new();
    for (request, command) in &train {
        match crate::imported::label_with(request, command, &intents) {
            Ok(l) => examples.push(Example {
                text: l.text,
                tokens: l.tokens,
                tags: l.tags,
                intent: l.intent.to_string(),
                slots: l.slots,
                command: Some(l.command),
            }),
            Err(why) => eprintln!("warning: imported phrasing left out ({why}): {request}"),
        }
    }
    Ok(examples)
}
