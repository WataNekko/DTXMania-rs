use std::collections::{HashMap, VecDeque};

use bevy::{
    input::{common_conditions::input_just_pressed, keyboard::Key},
    prelude::*,
};
use bevy_seedling::{
    firewheel::clock::{DurationSeconds, InstantSeconds},
    sample::SamplePlayer,
    time::{Audio, AudioTime},
};

use crate::{
    assets::{
        config::{Config, judgement::Judgement},
        song::{Chip, DrumNote},
    },
    gameplay::{GameplayState, LoadedSong, Return},
    input::DrumHitEvent,
};

pub struct PlayingPlugin;

impl Plugin for PlayingPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DrumChipHitEvent>()
            .add_message::<StrayDrumHitEvent>()
            .add_message::<DrumChipMissEvent>()
            .add_systems(
                OnEnter(GameplayState::Playing),
                ((setup_ui, spawn_chips).chain(), start_playback),
            )
            .add_systems(OnExit(GameplayState::Playing), cleanup_playback)
            .add_systems(
                PreUpdate,
                update_playback_time.run_if(in_state(GameplayState::Playing)),
            )
            .add_systems(
                Update,
                (
                    update_chips_pos,
                    (|mut commands: Commands| commands.trigger(Return))
                        .run_if(input_just_pressed(Key::Escape)),
                    play_bgm_chips,
                    autoplay_drum_chips,
                    (judge_drum_hits, auto_miss_drum_chips, log_hits_and_misses).chain(),
                )
                    .run_if(in_state(GameplayState::Playing)),
            );
    }
}

#[derive(Component, Reflect)]
#[reflect(Component)]
struct ChipLaneContainer {
    lane_note: DrumNote,
}

fn setup_ui(mut commands: Commands, song: Res<LoadedSong>) {
    let title = song.chart.title.clone();
    let lanes = [
        DrumNote::HiHatClose,
        DrumNote::Snare,
        DrumNote::BassDrum,
        DrumNote::HighTom,
        DrumNote::LowTom,
        DrumNote::Cymbal,
        DrumNote::FloorTom,
        DrumNote::HiHatOpen,
        DrumNote::RideCymbal,
        DrumNote::LeftCymbal,
        DrumNote::LeftPedal,
        DrumNote::LeftBass,
    ];

    commands.spawn((
        DespawnOnExit(GameplayState::Playing),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(50)),
            row_gap: px(50),
            ..default()
        },
        children![
            (Text::new(title)),
            (
                Node {
                    width: percent(100),
                    height: percent(100),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::End,
                    column_gap: px(14),
                    padding: UiRect::all(px(16)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.0, 0.0, 0.1)),
                Children::spawn(SpawnIter(lanes.into_iter().map(|lane_note| {
                    (
                        Node {
                            width: px(54),
                            height: percent(100),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(30),
                            ..default()
                        },
                        children![
                            (Text::new({
                                let mut lane = format!("{:?}", lane_note);
                                lane.retain(|c| c.is_uppercase());
                                lane
                            })),
                            (
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    margin: UiRect {
                                        left: px(5),
                                        right: px(5),
                                        ..default()
                                    },
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.1, 0.0, 0.0)),
                            ),
                            (
                                Name::new(format!("{:?} lane", lane_note)),
                                Node {
                                    position_type: PositionType::Absolute,
                                    bottom: px(0),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                ChipLaneContainer { lane_note },
                            )
                        ],
                    )
                })))
            )
        ],
    ));
}

#[derive(Component, Deref)]
struct ChipTime(DurationSeconds);

fn spawn_chips(
    lane_query: Query<(&ChipLaneContainer, Entity)>,
    mut commands: Commands,
    song: Res<LoadedSong>,
) {
    let lanes: HashMap<_, _> = lane_query
        .into_iter()
        .map(|(lane, entity)| (lane.lane_note, entity))
        .collect();

    for (note, chips) in &song.chart.drum_chips {
        let Some(&lane) = lanes.get(note) else {
            continue;
        };

        commands.entity(lane).with_children(|parent| {
            for chip in chips {
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(54),
                        height: px(10),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.8, 0.8, 0.0)),
                    ChipTime(chip.time),
                ));
            }
        });
    }
}

#[derive(Resource, Deref)]
struct PlaybackStart(InstantSeconds);

fn start_playback(mut commands: Commands, time: Res<Time<Audio>>) {
    commands.insert_resource(PlaybackStart(time.now()));
    commands.init_resource::<PlaybackHead>();
    commands.init_resource::<NextBgmChipIdx>();
    commands.init_resource::<NextDrumChipsIndices>();
    commands.init_resource::<DrumChipResolvers>();
}

fn cleanup_playback(mut commands: Commands) {
    commands.remove_resource::<PlaybackStart>();
    commands.remove_resource::<PlaybackHead>();
    commands.remove_resource::<NextBgmChipIdx>();
    commands.remove_resource::<NextDrumChipsIndices>();
    commands.remove_resource::<DrumChipResolvers>();
}

#[derive(Resource, Default, Deref, DerefMut)]
struct PlaybackHead(DurationSeconds);

fn update_playback_time(
    time: Res<Time<Audio>>,
    playback_start: Res<PlaybackStart>,
    mut playback_head: ResMut<PlaybackHead>,
) {
    **playback_head = time.now() - **playback_start;
}

fn update_chips_pos(
    chip_query: Query<(&ChipTime, &mut UiTransform)>,
    play_head: Res<PlaybackHead>,
) {
    for (ChipTime(chip_time), mut transform) in chip_query {
        const SCROLL_SPEED: f64 = 800.0;
        transform.translation.y = px((play_head.0.0 - chip_time.0) * SCROLL_SPEED);
    }
}

#[derive(Resource, Default)]
struct NextBgmChipIdx(usize);

fn play_bgm_chips(
    mut commands: Commands,
    song: Res<LoadedSong>,
    mut next_idx: ResMut<NextBgmChipIdx>,
    play_head: Res<PlaybackHead>,
) {
    let played_count = song.chart.bgm_chips[next_idx.0..]
        .iter()
        .take_while(|chip| chip.time <= **play_head)
        .inspect(|chip| {
            commands.spawn((
                DespawnOnExit(GameplayState::Playing),
                SamplePlayer::new(chip.audio.clone()),
            ));
        })
        .count();

    next_idx.0 += played_count;
}

#[derive(Resource, Default, Deref, DerefMut)]
struct NextDrumChipsIndices(HashMap<DrumNote, usize>);

fn autoplay_drum_chips(
    mut commands: Commands,
    song: Res<LoadedSong>,
    mut next_indices: ResMut<NextDrumChipsIndices>,
    play_head: Res<PlaybackHead>,
) {
    for (note, chips) in &song.chart.drum_chips {
        let next_idx = next_indices.entry(*note).or_default();

        let played_count = chips[*next_idx..]
            .iter()
            .take_while(|chip| chip.time <= **play_head)
            .inspect(|chip| {
                commands.spawn((
                    DespawnOnExit(GameplayState::Playing),
                    SamplePlayer::new(chip.audio.clone()),
                ));
            })
            .count();

        *next_idx += played_count;
    }
}

/// Keeps track of unresolved chips to be hit. Resolved chips are those that were successfully hit
/// and judged, or auto-missed by timing out (scrolling past the judgement window).
/// * [0..first_unresolved] is the all resolved region. Chips were either successfully hit or
///   auto-missed here.
/// * [first_unresolved..(first_unresolved + resolved_flags.len())] is the semi-processed region.
///   Here, some chips have been hit, some haven't. [resolved_flags] tells which chip is resolved in
///   this region.
/// * [(first_unresolved + resolved_flags.len())..] is the all unresolved region.
#[derive(Default)]
struct ChipResolver {
    first_unresolved: usize,
    resolved_flags: VecDeque<bool>,
}

impl ChipResolver {
    /// Returns the index and distance of the nearest unresolved chip to the provided timestamp.
    fn nearest_unresolved(
        &self,
        chips: &[impl Chip],
        time: DurationSeconds,
    ) -> Option<(usize, DurationSeconds)> {
        let mut past = None;
        let mut fut = None;

        // During a normal play using one input device, subsequent hit events should be after the
        // previous. So we'll first try searching from the all unresolved point forward, which is
        // the furthest of where the previous events have processed.
        let all_unresolved_forward = chips
            .iter()
            .enumerate()
            .skip(self.first_unresolved + self.resolved_flags.len());

        for i_chip @ (_, chip) in all_unresolved_forward {
            if chip.time() <= time {
                past = Some(i_chip);
            } else {
                fut = Some(i_chip);
                break;
            }
        }

        if past.is_none() {
            // We'll try going backward into the semi-processed region if the past unresolved chip
            // wasn't located.
            let semi_processed_backward = chips
                .iter()
                .enumerate()
                .skip(self.first_unresolved)
                .zip(&self.resolved_flags)
                .filter(|&(_, resolved)| !resolved)
                .rev();

            for (i_chip @ (_, chip), _) in semi_processed_backward {
                if chip.time() <= time {
                    past = Some(i_chip);
                    break;
                } else {
                    fut = Some(i_chip);
                }
            }
        }

        [
            past.map(|(i, chip)| (i, time - chip.time())),
            fut.map(|(i, chip)| (i, chip.time() - time)),
        ]
        .into_iter()
        .flatten()
        .min_by(|(_, dist_a), (_, dist_b)| dist_a.0.total_cmp(&dist_b.0))
    }

    /// Mark a chip as resolved. Used when the chip was successfully hit.
    fn resolve(&mut self, i: usize) {
        let Some(j) = i.checked_sub(self.first_unresolved) else {
            // Here, i is in [0..first_unresolved] so already resolved.
            return;
        };

        if let Some(resolved) = self.resolved_flags.get_mut(j) {
            // i is in semi-processed region.
            *resolved = true;

            while self
                .resolved_flags
                .pop_front_if(|resolved| *resolved)
                .is_some()
            {
                self.first_unresolved += 1;
            }
        } else {
            // i is in all unresolved region.
            // We'll expand the semi-processed region to resolve i.
            self.resolved_flags.resize(j, false);

            if self.resolved_flags.is_empty() {
                // But if there's no semi-processed region and the chip to be resolved is right at
                // the border of the all unresolved region, we'll simply shrink this border.
                self.first_unresolved += 1;
            } else {
                // Resolve i.
                self.resolved_flags.push_back(true);
            }
        }
    }

    /// Returns an iterator that goes through the unresolved chips before the given timestamp,
    /// resolving them and returning their index and reference.
    /// Used to auto-miss chips that scrolled past the judgement window.
    fn resolve_all_before<'a, T: Chip>(
        &mut self,
        chips: &'a [T],
        time: DurationSeconds,
    ) -> impl Iterator<Item = (usize, &'a T)> {
        std::iter::from_fn(move || {
            let i = self.first_unresolved;
            let chip = chips.get(i).filter(|&chip| chip.time() < time)?;

            self.first_unresolved += 1;

            if self.resolved_flags.pop_front().is_some() {
                while self
                    .resolved_flags
                    .pop_front_if(|resolved| *resolved)
                    .is_some()
                {
                    self.first_unresolved += 1;
                }
            }

            Some((i, chip))
        })
    }
}

#[derive(Resource, Default, Deref, DerefMut)]
struct DrumChipResolvers(HashMap<DrumNote, ChipResolver>);

#[derive(Debug)]
struct ChipHit {
    judgement: Judgement,
    distance: DurationSeconds,
}

#[derive(Message, Debug)]
struct DrumChipHitEvent(DrumNote, ChipHit);

#[derive(Message, Debug)]
struct StrayDrumHitEvent(DrumNote);

fn judge_drum_hits(
    mut drum_hits: MessageReader<DrumHitEvent>,
    play_start: Res<PlaybackStart>,
    song: Res<LoadedSong>,
    mut chip_resolvers: ResMut<DrumChipResolvers>,
    config: Res<Config>,
    mut drum_chip_hits: MessageWriter<DrumChipHitEvent>,
    mut stray_drum_hits: MessageWriter<StrayDrumHitEvent>,
) {
    for hit in drum_hits.read() {
        let hit_time = hit.instant - **play_start;

        if let Some(chips) = song.chart.drum_chips.get(&hit.note) {
            let chip_resolver = chip_resolvers.entry(hit.note).or_default();
            let nearest = chip_resolver.nearest_unresolved(chips, hit_time);

            if let Some((i, distance)) = nearest
                && let Some(judgement) = config.judge_window.drum.judge(distance)
            {
                chip_resolver.resolve(i);

                drum_chip_hits.write(DrumChipHitEvent(
                    hit.note,
                    ChipHit {
                        judgement,
                        distance,
                    },
                ));
                continue;
            }
        }

        stray_drum_hits.write(StrayDrumHitEvent(hit.note));
    }
}

#[derive(Message, Debug)]
struct DrumChipMissEvent(DrumNote, usize);

fn auto_miss_drum_chips(
    song: Res<LoadedSong>,
    mut chip_resolvers: ResMut<DrumChipResolvers>,
    play_head: Res<PlaybackHead>,
    config: Res<Config>,
    mut drum_chip_misses: MessageWriter<DrumChipMissEvent>,
) {
    for (&note, chips) in &song.chart.drum_chips {
        let chip_resolver = chip_resolvers.entry(note).or_default();
        let resolved = chip_resolver
            .resolve_all_before(chips, **play_head - config.judge_window.drum.half_width());

        drum_chip_misses.write_batch(resolved.map(|(i, _)| DrumChipMissEvent(note, i)));
    }
}

fn log_hits_and_misses(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut drum_chip_hits: MessageReader<DrumChipHitEvent>,
    mut drum_chip_misses: MessageReader<DrumChipMissEvent>,
    mut stray_drum_hits: MessageReader<StrayDrumHitEvent>,
    mut toggle_chip_hits: Local<bool>,
    mut toggle_chip_misses: Local<bool>,
    mut toggle_stray_hits: Local<bool>,
) {
    if keyboard.just_pressed(KeyCode::F5) {
        *toggle_chip_hits = !*toggle_chip_hits;
    }
    if keyboard.just_pressed(KeyCode::F6) {
        *toggle_chip_misses = !*toggle_chip_misses;
    }
    if keyboard.just_pressed(KeyCode::F7) {
        *toggle_stray_hits = !*toggle_stray_hits;
    }

    if !*toggle_chip_hits {
        for chip_hit in drum_chip_hits.read() {
            println!("{:?}", chip_hit);
        }
    }
    if *toggle_chip_misses {
        for chip_miss in drum_chip_misses.read() {
            println!("{:?}", chip_miss);
        }
    }
    if !*toggle_stray_hits {
        for stray_hit in stray_drum_hits.read() {
            println!("{:?}", stray_hit);
        }
    }
}
