# Biological inspiration

| Biology | In the code (`src/life/body.rs`) | Simplification |
|---|---|---|
| Metabolism | `energy`, `basal_cost`, `fire_cost` | A single reserve |
| Habituation | `Trace::habituation`, with recovery | Neutral stimuli only |
| Hebbian plasticity | `strengthen`, `link_retention` | Simultaneity to the exact step |
| Innate reflexes | `Physiology::valence` | food and danger are hard-coded |
| Refractory period | `Seen`: one cascade, one perception | Per cascade, not per duration |
| Conditioning | `associate`: a scent takes the meaning of what follows it | No extinction without an event |
| Prediction error | `surprise`: learn only from the gap with what was expected (Rescorla-Wagner) | Optional, off by default |
| Chemotaxis | `Effect::Push`: each point of the membrane pushes | Constant speed |
| Cytoplasm | `Signal::Nutrient`, `diffusion` | Between ring neighbours |

Habituation exists in real single-celled organisms (*Stentor*, *Physarum*). Hebbian learning was described
between neurons: applying it to an amoeba is a choice of this project.
