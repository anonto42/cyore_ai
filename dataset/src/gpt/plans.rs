// Multi-step plans (add-tiny-gpt): goals too big for one command, answered with a few catalog
// commands in a sensible order. The agent shows the whole plan, then checks and confirms each
// step on its own, so a plan is never more than a list of ordinary proposals.
//
// Every step is an intent from the catalog, filled the way the generator fills it, so a plan
// can only contain commands Cyore already knows are safe. Goals have training phrasings and
// separate development phrasings, so dev measures whether the model understood the goal, not
// whether it remembers a sentence.

use std::collections::BTreeMap;

use crate::catalog::{INTENTS, POOLS};
use crate::random::Rng;
use crate::template::Template;

/// Which held-out role a phrasing or slot value belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Split {
    Train,
    Dev,
}

pub struct Goal {
    /// The intents to run, in order (2–4).
    pub steps: &'static [&'static str],
    /// Training phrasings. `{host}`, `{file}` … take a value from that catalog pool.
    pub train: &'static [&'static str],
    /// Development phrasings (never used for training).
    pub dev: &'static [&'static str],
}

pub const GOALS: &[Goal] = &[
    Goal {
        steps: &["ip_addresses", "routes", "open_ports"],
        train: &[
            "check my network setup",
            "look over my network configuration",
            "give me an overview of my network",
            "what does my network look like",
            "inspect the network settings on this machine",
        ],
        dev: &["walk me through my network config", "audit my networking"],
    },
    Goal {
        steps: &["os_info", "uptime", "memory", "disk_space"],
        train: &[
            "give me a system overview",
            "how is this machine doing",
            "summarise the state of my computer",
            "show me a health report for this system",
            "general system check please",
        ],
        dev: &[
            "quick health check of the box",
            "what's the overall state of this pc",
        ],
    },
    Goal {
        steps: &["disk_space", "folder_sizes"],
        train: &[
            "find out what is using my disk",
            "check my storage and which folders are big",
            "where did my disk space go",
            "investigate disk usage here",
        ],
        dev: &["why is my drive filling up", "break down my storage use"],
    },
    Goal {
        steps: &["uptime", "top_cpu", "memory"],
        train: &[
            "why is my computer slow",
            "the machine feels sluggish, check it",
            "find out what is slowing this pc down",
            "is something hogging my system",
        ],
        dev: &["my laptop is lagging, investigate", "diagnose the slowness"],
    },
    Goal {
        steps: &["git_status", "git_log", "git_diff"],
        train: &[
            "review the state of this repo",
            "catch me up on this git repository",
            "what's going on in this project's git",
            "summarise my repo before I commit",
        ],
        dev: &["give me the git rundown", "where am I with this repository"],
    },
    Goal {
        steps: &["git_current_branch", "git_remotes", "git_status"],
        train: &[
            "am I ready to push",
            "check the branch and remotes before pushing",
            "what branch and remote am I on",
        ],
        dev: &["sanity check before a push"],
    },
    Goal {
        steps: &["whoami", "logged_in_users", "login_history"],
        train: &[
            "who is using this machine",
            "check who has been logging in",
            "show me the users on this computer and recent logins",
        ],
        dev: &["any other people on this system?"],
    },
    Goal {
        steps: &["user_groups", "network_connections", "suid_files"],
        train: &[
            "do a quick security check",
            "look for anything suspicious on this machine",
            "basic security review of my system",
        ],
        dev: &["is my box compromised, take a look"],
    },
    Goal {
        steps: &["cpu_info", "cpu_count", "memory", "block_devices"],
        train: &[
            "what hardware does this machine have",
            "describe my computer's hardware",
            "tell me about the cpu memory and disks",
        ],
        dev: &["spec sheet for this pc"],
    },
    Goal {
        steps: &["dns_lookup", "ping_host"],
        train: &[
            "check if {host} is reachable",
            "is {host} up and where does it point",
            "troubleshoot my connection to {host}",
            "can I reach {host}",
        ],
        dev: &["diagnose why {host} won't load"],
    },
    Goal {
        steps: &["file_type", "file_info", "file_checksum"],
        train: &[
            "inspect the file {file}",
            "tell me everything about {file}",
            "check out {file} for me",
        ],
        dev: &["give {file} a once-over"],
    },
    Goal {
        steps: &["file_type", "elf_header", "file_strings"],
        train: &[
            "analyse the binary {file}",
            "reverse engineer {file} a little",
            "what kind of program is {file}",
        ],
        dev: &["dig into the executable {file}"],
    },
    Goal {
        steps: &["current_dir", "list_files"],
        train: &[
            "where am I and what is here",
            "orient me in this folder",
            "show my location and its contents",
        ],
        dev: &["get my bearings in this directory"],
    },
];

/// How a plan reply begins, by number of steps (words, not digits: a count is not in the
/// request, and the model should not learn to invent numbers).
fn opening(steps: usize, rng: &mut Rng) -> String {
    let n = match steps {
        2 => "two",
        3 => "three",
        _ => "four",
    };
    let forms = [
        format!("Here is a plan in {n} steps:"),
        format!("I'll do this in {n} steps:"),
        format!("{} steps:", capitalise(n)),
        format!("Let's check {n} things:"),
    ];
    forms[rng.below(forms.len())].clone()
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// One planned goal: the request and its commands.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub request: String,
    pub opening: String,
    pub commands: Vec<String>,
}

/// A random plan for `split`: a phrasing, its slot filled from that split's pool values (train
/// pools for Train, test pools for Dev, as the command dataset does), and the commands.
pub fn sample(split: Split, rng: &mut Rng) -> Result<Plan, String> {
    let goal = rng.choose(GOALS);
    let phrasing = *rng.choose(match split {
        Split::Train => goal.train,
        Split::Dev => goal.dev,
    });
    let mut values = BTreeMap::new();
    let mut request = phrasing.to_string();
    for pool in POOLS {
        let placeholder = format!("{{{}}}", pool.name);
        if request.contains(&placeholder) {
            let value = *rng.choose(match split {
                Split::Train => pool.train,
                Split::Dev => pool.test,
            });
            request = request.replace(&placeholder, value);
            values.insert(pool.name.to_string(), value.to_string());
        }
    }
    let mut commands = Vec::new();
    for step in goal.steps {
        let intent = INTENTS
            .iter()
            .find(|i| i.name == *step)
            .ok_or_else(|| format!("plan step {step} is not an intent"))?;
        let template = Template::parse(intent.command.ok_or("unknown has no command")?)?;
        // Give the template only the values it has slots for.
        let mine: BTreeMap<String, String> = values
            .iter()
            .filter(|(k, _)| template.slots().iter().any(|(name, _)| name == k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        commands.push(template.fill(&mine)?);
    }
    Ok(Plan {
        request,
        opening: opening(goal.steps.len(), rng),
        commands,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::ALLOWLIST;

    #[test]
    fn test_every_goal_is_valid() {
        for goal in GOALS {
            assert!((2..=4).contains(&goal.steps.len()), "{:?}", goal.steps);
            assert!(
                goal.train.len() >= 3 && !goal.dev.is_empty(),
                "{:?}",
                goal.steps
            );
            for p in goal.dev {
                assert!(!goal.train.contains(p), "dev phrasing in train: {p}");
            }
        }
        // Every phrasing of every goal produces a plan of allowlisted, fully filled commands.
        let mut rng = Rng::new(1);
        for _ in 0..500 {
            for split in [Split::Train, Split::Dev] {
                let plan = sample(split, &mut rng).unwrap();
                assert!(!plan.request.contains('{'), "{}", plan.request);
                for c in &plan.commands {
                    let program = c.split_whitespace().next().unwrap();
                    assert!(ALLOWLIST.contains(&program), "{c}");
                    assert!(!c.contains('{'), "{c}");
                }
            }
        }
    }

    #[test]
    fn test_slot_values_reach_the_commands() {
        let mut rng = Rng::new(4);
        let plan = (0..1000)
            .map(|_| sample(Split::Train, &mut rng).unwrap())
            .find(|p| p.commands.iter().any(|c| c.starts_with("ping")))
            .expect("a host plan");
        let host = plan.commands[1].split_whitespace().last().unwrap();
        assert!(plan.request.contains(host), "{plan:?}");
        assert_eq!(plan.commands[0], format!("getent hosts {host}"));
    }

    #[test]
    fn test_seeded() {
        let a: Vec<Plan> = {
            let mut rng = Rng::new(9);
            (0..20)
                .map(|_| sample(Split::Train, &mut rng).unwrap())
                .collect()
        };
        let b: Vec<Plan> = {
            let mut rng = Rng::new(9);
            (0..20)
                .map(|_| sample(Split::Train, &mut rng).unwrap())
                .collect()
        };
        assert_eq!(a, b);
    }
}
