# Open World Earth: research references
_Mirrored from the plan document at https://claude.ai/artifact/3rtAUZPGji4G4wfyWUWDJ4 on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

These are the papers, talks and open projects the plans draw on, grouped by system. Each link was located by search on 18 December 2026. The summaries of what each is used for come from general knowledge of the work, so the Architect agent reads each source in full and records what was adopted when its phase is planned. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Rendering

| Reference | Used for |
| --- | --- |
| [Karis, Stubbe and Wihlidal, A Deep Dive into Nanite Virtualized Geometry, SIGGRAPH 2021](https://advances.realtimerendering.com/s2021/Karis_Nanite_SIGGRAPH_Advances_2021_final.pdf) | Dense geometry streamed and selected by pixel error |
| [Haar and Aaltonen, GPU-Driven Rendering Pipelines, SIGGRAPH 2015](https://advances.realtimerendering.com/s2015/aaltonenhaar_siggraph2015_combined_final_footer_220dpi.pdf) | Culling and drawing large scenes on the graphics card |
| [Hillaire, A Scalable and Production Ready Sky and Atmosphere Rendering Technique, 2020](https://diglib.eg.org/handle/10.1111/cgf14050) | Sky and atmosphere from ground level to space |
| [Schneider, The Real-time Volumetric Cloudscapes of Horizon Zero Dawn, SIGGRAPH 2015](https://advances.realtimerendering.com/s2015/index.html) | Volumetric clouds |
| [Tessendorf, Simulating Ocean Water](https://jtessen.people.clemson.edu/reports/papers_files/coursenotes2004.pdf) | Ocean wave spectrum |
| [Garland and Heckbert, Surface Simplification Using Quadric Error Metrics, 1997](https://www.cs.cmu.edu/~garland/quadrics/quadrics.html) | Automatic detail levels |
| [van Muijden, GPU-Based Procedural Placement in Horizon Zero Dawn, GDC 2017](https://www.guerrilla-games.com/read/gpu-based-procedural-placement-in-horizon-zero-dawn) | Placing plants and small objects |

## Terrain and large worlds

| Reference | Used for |
| --- | --- |
| [Strugar, Continuous Distance-Dependent Level of Detail for Rendering Heightmaps](https://github.com/fstrugar/CDLOD) | Terrain quadtree with smooth transitions |
| [Losasso and Hoppe, Geometry Clipmaps, SIGGRAPH 2004](https://hhoppe.com/proj/geomclipmap/) | Alternative terrain method for comparison |
| [Thorne, Using a Floating Origin to Improve Fidelity and Performance of Large, Distributed Virtual Worlds, 2005](https://researchr.org/publication/Thorne05) | Precision far from the origin |
| [big\_space](https://github.com/aevyrie/big_space) | Integer grid coordinates in the Bevy adapter |
| [OGC 3D Tiles specification](https://docs.ogc.org/cs/18-053r2/18-053r2.html) | Streamed tile format and the pixel-error rule |

## Procedural cities

| Reference | Used for |
| --- | --- |
| [Müller, Wonka, Haegler, Ulmer and Van Gool, Procedural Modeling of Buildings, SIGGRAPH 2006](https://history.siggraph.org/?p=113547) | Building grammar from footprints |
| [Parish and Müller, Procedural Modeling of Cities, SIGGRAPH 2001](https://history.siggraph.org/?p=116923) | Road and lot generation where data is missing |

## Physics and destruction

| Reference | Used for |
| --- | --- |
| [Macklin, Müller and Chentanez, XPBD, 2016](https://matthias-research.github.io/pages/publications/XPBD.pdf) | Ropes, cloth and soft constraints |
| [Müller, Chentanez and Kim, Real Time Dynamic Fracture with Volumetric Approximate Convex Decompositions, SIGGRAPH 2013](https://history.siggraph.org/?p=108389) | Fracture of rigid objects |
| [Rapier user guide: character controller](https://rapier.rs/docs/user_guides/templates/character_controller/) | Baseline behaviour for the character controller |
| [Kerner, Water interaction model for boats in video games](https://www.gamedeveloper.com/programming/water-interaction-model-for-boats-in-video-games-part-2) | Buoyancy and hull forces |
| [Pacejka, Tire and Vehicle Dynamics](https://shop.elsevier.com/books/tire-and-vehicle-dynamics/pacejka/978-0-08-097016-5) | Tyre grip curve |
| [Rothermel, A mathematical model for predicting fire spread in wildland fuels, 1972](https://www.fs.usda.gov/rm/pubs_int/int_rp115.pdf) | Fire spread by fuel, wind and slope |

## People, traffic and animals

| Reference | Used for |
| --- | --- |
| [Helbing and Molnár, Social force model for pedestrian dynamics, 1995](https://arxiv.org/abs/cond-mat/9805244) | Pedestrian movement |
| [van den Berg, Guy, Lin and Manocha, Reciprocal n-body collision avoidance, and the RVO2 library](https://gamma.cs.unc.edu/RVO2/) | Local avoidance in crowds |
| [Treiber, Hennecke and Helbing, Congested traffic states in empirical observations and microscopic simulations, 2000](https://arxiv.org/abs/cond-mat/0002177) | Car-following behaviour |
| [Eclipse SUMO](https://sumo.dlr.de/docs/SUMO_at_a_Glance.html) | Reference traffic simulator for validation |
| [Orkin, Three States and a Plan: The A.I. of F.E.A.R., GDC 2006](https://pages.cs.wisc.edu/~dyer/cs540/handouts/gdc2006_orkin_jeff_fear.pdf) | Goal-oriented action planning |
| [Holden, Kanoun, Perepichka and Popa, Learned Motion Matching, SIGGRAPH 2020](https://www.theorangeduck.com/page/learned-motion-matching) | Character animation |
| [Clavet, Motion Matching and The Road to Next-Gen Animation, GDC 2016](https://www.gdcvault.com/play/1022985/Motion-Matching-and-The-Road) | Character animation |

## Networking

| Reference | Used for |
| --- | --- |
| [Ford, Overwatch Gameplay Architecture and Netcode, GDC 2017](https://gdcvault.com/play/1024001) | Prediction, correction and entity architecture |
| [lightyear](https://github.com/cBournhonesque/lightyear) | First networking adapter |

## Audio

| Reference | Used for |
| --- | --- |
| [Raghuvanshi and Snyder, Parametric Directional Coding for Precomputed Sound Propagation, 2018](https://www.microsoft.com/en-us/research/publication/parametric-directional-coding-precomputed-sound-propagation/) | Baked acoustics |
| [Steam Audio](https://partner.steamgames.com/doc/features/steam_audio?language=english) | Occlusion and reverberation adapter candidate |

## Interface and accessibility

| Reference | Used for |
| --- | --- |
| [Xbox Accessibility Guidelines](https://learn.microsoft.com/en-us/gaming/accessibility/guidelines) | Accessibility checklist |

## Data and formats

| Reference | Used for |
| --- | --- |
| [Overture Maps buildings](https://docs.overturemaps.org/guides/buildings) and [places](https://docs.overturemaps.org/guides/places) | Footprints, heights and points of interest |
| [Copernicus DEM](https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM) | Global terrain |
| [Protomaps basemaps](https://docs.protomaps.com/basemaps/downloads) | Global street map tiles |
| [Khronos glTF interactivity extension](https://www.khronos.org/news/press/gltf-interactivity-extension-submitted-for-ratification) | Standard path for model behaviour data |
| [WebGPU implementation status](https://github.com/gpuweb/gpuweb/wiki/implementation-status) | Browser support |

## Gaps to research before their phase

- Structural collapse methods for large buildings.
- Population synthesis from census data.
- Wave breaking and surf simulation at interactive rates.
- Flight dynamics validation against JSBSim.
- Open sources of character animation with clear licences.
