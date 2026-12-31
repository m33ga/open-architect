//! Sequence diagram layout: activation bars (execution specifications),
//! message end points, destruction marks and message numbers
//! (FR-VIS-178 to FR-VIS-181, FR-VIS-241, FR-VIS-266, FR-UML-187 to
//! FR-UML-192).
//!
//! The baseline stores the vertical position of each message and derives
//! the activations from the message order. The rules here follow the
//! public screenshots (`exampleofasequencediagram.png`, `d-message.png`,
//! `d-selfmessage.png`, `sequencediagramselfmessages.png`), UML's
//! implicit return semantics and Enterprise Architect 17.2's own drawings
//! (`docs/research/sequence-storage.md`, section 6); they are recorded as
//! inferred in `docs/decisions/0006-uml-coverage.md`:
//!
//! - Messages are processed top down. A message whose sender is not in the
//!   current call chain (or a found message, or one flagged "Start New
//!   Message Group") ends every open activation and starts a new group.
//! - The sender of a call or signal gets an activation if it has none; the
//!   receiver gets a new activation starting at the message, nested one
//!   level deeper (offset right by half the bar width) when it is already
//!   active.
//! - A call from a lifeline lower in the chain implicitly returns from the
//!   activations above it; a reply ends the sender's activation at the
//!   reply. An activation ends `tail` after the last message it took part
//!   in after it started, or `min_height` after it starts when there is
//!   none.
//! - An asynchronous call ends the sender's activation `tail` below it; a
//!   later call to the sender starts a new activation.
//! - A self message opens a short nested activation, `self_height` high,
//!   where the loop returns.
//! - An activation reaches `tail` below every activation nested in it.
//! - A delete message activates its target like a call; the target's
//!   lifeline ends with a cross `destroy_gap` below that activation.

use serde::{Deserialize, Serialize};

use oa_geom::Point;

/// What a message does (FR-UML-181, FR-UML-186).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageSort {
    /// An operation call or a signal.
    #[default]
    Call,
    /// A reply (Is Return).
    Reply,
    /// Lifecycle New: creates the target lifeline.
    Create,
    /// Lifecycle Delete: destroys the target lifeline.
    Delete,
}

/// Per message activation overrides (FR-UML-190).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ActivationFlags {
    /// Start New Message Group.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub new_group: bool,
    /// End Source Activation after this message.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub end_source: bool,
    /// End Target Activation right after this message.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub end_target: bool,
}

/// A lifeline: the centre of its stem and the vertical extent of the stem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SequenceLifeline {
    /// X of the stem.
    pub center_x: f64,
    /// Top of the stem (below the head).
    pub top: f64,
    /// Bottom of the stem.
    pub bottom: f64,
}

/// One end of a message.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MessageEnd {
    /// A lifeline, by index.
    Lifeline(usize),
    /// Anything else (Endpoint, Gate, Fragment border) at this x.
    Point(f64),
}

/// A message, in diagram order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SequenceMessage {
    /// Sender.
    pub source: MessageEnd,
    /// Receiver.
    pub target: MessageEnd,
    /// Vertical position of the message line.
    pub y: f64,
    /// What the message does.
    pub sort: MessageSort,
    /// A synchronous call (the caller waits); `false` for an
    /// asynchronous one.
    pub synchronous: bool,
    /// Activation overrides.
    pub flags: ActivationFlags,
}

/// Sizes of the layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SequenceOptions {
    /// Width of an activation bar (focus of control, FR-VIS-181).
    pub activation_width: f64,
    /// Height of an activation no later message takes part in
    /// (`exampleofasequencediagram.png`: 10 px squares).
    pub min_height: f64,
    /// Length of an activation beyond its last message.
    pub tail: f64,
    /// Height of the nested activation a self message returns into.
    pub self_height: f64,
    /// Drop of a self message from where it leaves to where it returns.
    pub self_drop: f64,
    /// Horizontal reach of a self message loop from the edge it leaves.
    pub self_reach: f64,
    /// Distance from the end of a deleted lifeline's last activation to
    /// the centre of its destruction cross.
    pub destroy_gap: f64,
    /// Draw activations at all (`SuppressFOC` off).
    pub activations: bool,
}

impl Default for SequenceOptions {
    fn default() -> Self {
        Self {
            activation_width: 10.0,
            min_height: 10.0,
            // Enterprise Architect 17.2 ends a bar 15 px below its last
            // message and draws the bar a self message returns into 11 px
            // high (`exampleofasequencediagram.png` "check" too).
            tail: 15.0,
            self_height: 11.0,
            // `exampleofasequencediagram.png`: "addItem" and "check" loop
            // 40 px out from the bar and return 15 to 16 px lower.
            self_drop: 15.0,
            self_reach: 40.0,
            // The cross of ":Cart Item" is centred 30 px below the end of
            // the 10 px activation its delete message opens.
            destroy_gap: 30.0,
            activations: true,
        }
    }
}

/// An activation bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Activation {
    /// The lifeline.
    pub lifeline: usize,
    /// Nesting level, 0 for the outermost.
    pub level: u32,
    /// Top.
    pub top: f64,
    /// Bottom.
    pub bottom: f64,
}

/// The layout of a sequence diagram.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SequenceLayout {
    /// Every activation bar.
    pub activations: Vec<Activation>,
    /// The polyline of each message, from sender to receiver.
    pub routes: Vec<Vec<Point>>,
    /// Where each lifeline is destroyed, if it is.
    pub destroyed: Vec<Option<f64>>,
    /// The hierarchical number of each message (FR-VIS-266): group, then
    /// position in the group from 0 (`d-message.png` "1.2",
    /// `sequencediagramselfmessages.png` "1.0").
    pub numbers: Vec<String>,
}

impl SequenceLayout {
    /// The left and right x of an activation bar.
    pub fn bar_span(lifeline: &SequenceLifeline, level: u32, width: f64) -> (f64, f64) {
        let left = lifeline.center_x - width / 2.0 + f64::from(level) * width / 2.0;
        (left, left + width)
    }
}

/// An activation being built.
#[derive(Debug, Clone, Copy)]
struct Open {
    index: usize,
    last: f64,
}

struct Builder<'a> {
    lifelines: &'a [SequenceLifeline],
    options: SequenceOptions,
    activations: Vec<Activation>,
    /// Open activations per lifeline, innermost last.
    open: Vec<Vec<Open>>,
    /// The call chain of the current group, innermost last.
    chain: Vec<(usize, usize)>,
}

impl Builder<'_> {
    fn start(&mut self, lifeline: usize, y: f64) -> usize {
        let level = u32::try_from(self.open[lifeline].len()).unwrap_or(u32::MAX);
        let index = self.activations.len();
        self.activations.push(Activation {
            lifeline,
            level,
            top: y,
            bottom: y + self.options.min_height,
        });
        self.open[lifeline].push(Open { index, last: y });
        index
    }

    /// Ends the innermost open activation of `lifeline` at `y` at the
    /// earliest; returns its index.
    fn end_innermost(&mut self, lifeline: usize, y: f64) -> Option<usize> {
        let open = self.open[lifeline].pop()?;
        let a = &mut self.activations[open.index];
        a.bottom = y.max(a.top + self.options.min_height);
        self.chain.retain(|&(_, i)| i != open.index);
        Some(open.index)
    }

    /// Ends a closed-by-chain activation with its natural length: `tail`
    /// below the last message after its start, `min_height` when there is
    /// none.
    fn finish(&mut self, open: Open) {
        let a = &mut self.activations[open.index];
        let min = a.top + self.options.min_height;
        a.bottom = if open.last > a.top {
            (open.last + self.options.tail).max(min)
        } else {
            min
        };
    }

    /// Ends every open activation: the callers waiting in the chain stay
    /// active until the group's last message (`until`), as the screenshots
    /// show.
    fn end_all(&mut self, until: f64) {
        for lifeline in 0..self.open.len() {
            while let Some(mut open) = self.open[lifeline].pop() {
                open.last = open.last.max(until);
                self.finish(open);
            }
        }
        self.chain.clear();
    }

    /// Pops the chain down to `lifeline`'s activation, ending what was
    /// called from it (implicit returns). Returns `false` when the
    /// lifeline is not in the chain.
    fn unwind_to(&mut self, lifeline: usize) -> bool {
        let Some(pos) = self.chain.iter().rposition(|&(l, _)| l == lifeline) else {
            return false;
        };
        while self.chain.len() > pos + 1 {
            let Some((l, _)) = self.chain.last().copied() else {
                break;
            };
            if let Some(open) = self.open[l].pop() {
                self.finish(open);
            }
            self.chain.pop();
        }
        true
    }

    fn touch(&mut self, lifeline: usize, y: f64) {
        if let Some(open) = self.open[lifeline].last_mut() {
            open.last = open.last.max(y);
        }
    }

    fn innermost(&self, lifeline: usize) -> Option<usize> {
        self.open[lifeline].last().map(|o| o.index)
    }

    /// The x where a message touches `end` at `y`, facing `toward`.
    fn end_x(&self, end: MessageEnd, activation: Option<usize>, toward: f64) -> f64 {
        match end {
            MessageEnd::Point(x) => x,
            MessageEnd::Lifeline(l) => {
                let line = &self.lifelines[l];
                match activation.filter(|_| self.options.activations) {
                    Some(i) => {
                        let (left, right) = SequenceLayout::bar_span(
                            line,
                            self.activations[i].level,
                            self.options.activation_width,
                        );
                        if toward >= line.center_x { right } else { left }
                    }
                    None => line.center_x,
                }
            }
        }
    }
}

/// Makes every activation reach `tail` below the activations nested in
/// it: a nested execution happens within the one it is nested in, and the
/// baseline's screenshots never end an outer bar level with a nested one
/// (`exampleofasequencediagram.png` "addItem" and "check",
/// `sdinteractionfragment.png` "tallyItem" and "retrieveChange").
fn enclose_nested(activations: &mut [Activation], tail: f64) {
    let mut order: Vec<usize> = (0..activations.len()).collect();
    // Innermost first, so that a grown bar grows the one around it too.
    order.sort_by_key(|&i| std::cmp::Reverse(activations[i].level));
    for i in order {
        let inner = activations[i];
        if inner.level == 0 {
            continue;
        }
        // The bar it is nested in: one level out on the same lifeline,
        // the latest to start at or above it.
        let outer = activations
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.lifeline == inner.lifeline && a.level + 1 == inner.level && a.top <= inner.top
            })
            .max_by(|(_, a), (_, b)| a.top.total_cmp(&b.top))
            .map(|(j, _)| j);
        if let Some(j) = outer {
            let a = &mut activations[j];
            a.bottom = a.bottom.max(inner.bottom + tail);
        }
    }
}

fn center(lifelines: &[SequenceLifeline], end: MessageEnd) -> f64 {
    match end {
        MessageEnd::Lifeline(l) => lifelines[l].center_x,
        MessageEnd::Point(x) => x,
    }
}

/// Lays out the activations and message routes of a sequence diagram.
/// Messages must be given in diagram order.
#[expect(clippy::too_many_lines, reason = "one pass over the messages")]
pub fn layout_sequence(
    lifelines: &[SequenceLifeline],
    messages: &[SequenceMessage],
    options: &SequenceOptions,
) -> SequenceLayout {
    let mut b = Builder {
        lifelines,
        options: *options,
        activations: Vec::new(),
        open: vec![Vec::new(); lifelines.len()],
        chain: Vec::new(),
    };
    let mut destroyed: Vec<Option<f64>> = vec![None; lifelines.len()];
    let mut routes = Vec::with_capacity(messages.len());
    let mut numbers = Vec::with_capacity(messages.len());
    let (mut group, mut position) = (0u32, 0u32);
    let mut group_last = f64::NEG_INFINITY;
    for m in messages {
        let src = match m.source {
            MessageEnd::Lifeline(l) => Some(l),
            MessageEnd::Point(_) => None,
        };
        let tgt = match m.target {
            MessageEnd::Lifeline(l) => Some(l),
            MessageEnd::Point(_) => None,
        };
        let in_chain = src.is_some_and(|s| b.chain.iter().any(|&(l, _)| l == s));
        let new_group = m.flags.new_group
            || b.chain.is_empty()
            || src.is_none()
            || (!in_chain && m.sort != MessageSort::Reply);
        if new_group {
            if group > 0 {
                b.end_all(group_last);
            }
            group += 1;
            position = 0;
        }
        numbers.push(format!("{group}.{position}"));
        position += 1;

        // The sender's activation.
        let mut source_bar = None;
        if let Some(s) = src {
            if !b.unwind_to(s) && m.sort != MessageSort::Reply {
                let i = b.start(s, m.y);
                b.chain.push((s, i));
            }
            source_bar = b.innermost(s);
            b.touch(s, m.y);
        }
        let self_message = src.is_some() && src == tgt;
        let tx = center(lifelines, m.target);
        let sx = center(lifelines, m.source);
        let route = if self_message {
            let s = src.unwrap_or_default();
            let back = m.y + options.self_drop;
            let x0 = b.end_x(m.source, source_bar, f64::INFINITY);
            b.touch(s, back);
            let nested = b.start(s, back);
            // A self call returns at once (`d-selfmessage.png`).
            if b.open[s].pop().is_some() {
                let a = &mut b.activations[nested];
                a.bottom = a.top + options.self_height;
            }
            let x1 = b.end_x(m.target, Some(nested), f64::INFINITY);
            let reach = x0 + options.self_reach;
            vec![
                Point::new(x0, m.y),
                Point::new(reach, m.y),
                Point::new(reach, back),
                Point::new(x1, back),
            ]
        } else {
            let mut target_bar = None;
            match (m.sort, tgt) {
                (MessageSort::Call, Some(t)) => {
                    let i = b.start(t, m.y);
                    b.chain.push((t, i));
                    target_bar = Some(i);
                }
                (MessageSort::Reply, _) => {
                    if let Some(s) = src
                        && source_bar.is_some()
                    {
                        b.end_innermost(s, m.y + options.tail);
                    }
                    if let Some(t) = tgt {
                        if b.unwind_to(t) {
                            b.touch(t, m.y);
                            target_bar = b.innermost(t);
                        } else {
                            // A reply to an idle lifeline shows a short
                            // activation (`exampleofasequencediagram.png`).
                            let i = b.start(t, m.y);
                            if let Some(open) = b.open[t].pop() {
                                b.finish(open);
                            }
                            target_bar = Some(i);
                        }
                    }
                }
                (MessageSort::Delete, Some(t)) => {
                    // The deleted lifeline takes the message in a short
                    // activation and ends with a cross below it.
                    let i = b.start(t, m.y);
                    if let Some(open) = b.open[t].pop() {
                        b.finish(open);
                    }
                    while let Some(open) = b.open[t].pop() {
                        b.finish(open);
                    }
                    let end = b.activations[i].bottom;
                    destroyed[t] = Some(end + options.destroy_gap);
                    target_bar = Some(i);
                }
                _ => {}
            }
            let x0 = b.end_x(m.source, source_bar, tx);
            let x1 = if m.sort == MessageSort::Create {
                tx
            } else {
                b.end_x(m.target, target_bar, sx)
            };
            vec![Point::new(x0, m.y), Point::new(x1, m.y)]
        };
        group_last = route.iter().map(|p| p.y).fold(m.y, f64::max);
        routes.push(route);
        // An asynchronous call does not wait: the sender's activation ends
        // below it (Enterprise Architect 17.2).
        if !m.synchronous
            && m.sort == MessageSort::Call
            && !self_message
            && let Some(s) = src
        {
            b.end_innermost(s, m.y + options.tail);
        }
        if m.flags.end_target
            && let Some(t) = tgt
            && !self_message
        {
            b.end_innermost(t, m.y + options.min_height);
        }
        if m.flags.end_source
            && let Some(s) = src
        {
            b.end_innermost(s, m.y);
        }
    }
    b.end_all(group_last);
    enclose_nested(&mut b.activations, options.tail);
    // Stems end where the lifeline does; bars never run past it.
    for a in &mut b.activations {
        let line = &lifelines[a.lifeline];
        let end = destroyed[a.lifeline].unwrap_or(line.bottom);
        a.bottom = a.bottom.min(end.max(a.top));
    }
    if !options.activations {
        b.activations.clear();
    }
    SequenceLayout {
        activations: b.activations,
        routes,
        destroyed,
        numbers,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{
        ActivationFlags, MessageEnd, MessageSort, SequenceLayout, SequenceLifeline,
        SequenceMessage, SequenceOptions, layout_sequence,
    };

    fn lines(n: usize) -> Vec<SequenceLifeline> {
        (0..n)
            .map(|i| SequenceLifeline {
                #[expect(clippy::cast_precision_loss, reason = "small test counts")]
                center_x: 100.0 + 200.0 * i as f64,
                top: 60.0,
                bottom: 600.0,
            })
            .collect()
    }

    fn msg(from: usize, to: usize, y: f64, sort: MessageSort) -> SequenceMessage {
        SequenceMessage {
            source: MessageEnd::Lifeline(from),
            target: MessageEnd::Lifeline(to),
            y,
            sort,
            synchronous: true,
            flags: ActivationFlags::default(),
        }
    }

    /// FR-VIS-180: a call activates the receiver from the message on; the
    /// message ends on the bar edge facing the sender.
    #[test]
    fn fr_vis_180_call_activates_the_receiver() {
        let l = lines(2);
        let layout = layout_sequence(
            &l,
            &[msg(0, 1, 100.0, MessageSort::Call)],
            &SequenceOptions::default(),
        );
        assert_eq!(layout.activations.len(), 2);
        let target = layout.activations.iter().find(|a| a.lifeline == 1).unwrap();
        assert!((target.top - 100.0).abs() < 1e-9);
        assert_eq!(layout.routes[0][0].x, 105.0);
        assert_eq!(layout.routes[0][1].x, 295.0);
        assert_eq!(layout.numbers, ["1.0"]);
    }

    /// FR-VIS-180: a nested call on an active lifeline is offset right by
    /// half the bar width; a reply ends the activation at the reply.
    #[test]
    fn fr_vis_180_nested_activation_and_reply() {
        let l = lines(2);
        let layout = layout_sequence(
            &l,
            &[
                msg(0, 1, 100.0, MessageSort::Call),
                msg(1, 0, 130.0, MessageSort::Call),
                msg(0, 1, 160.0, MessageSort::Reply),
                msg(1, 0, 200.0, MessageSort::Reply),
            ],
            &SequenceOptions::default(),
        );
        let nested = layout
            .activations
            .iter()
            .find(|a| a.lifeline == 0 && a.level == 1)
            .unwrap();
        assert!((nested.top - 130.0).abs() < 1e-9);
        // A reply ends the activation one tail length below it.
        assert!((nested.bottom - 175.0).abs() < 1e-9);
        let (left, _) = SequenceLayout::bar_span(&l[0], 1, 10.0);
        assert!((left - 100.0).abs() < 1e-9);
        let callee = layout.activations.iter().find(|a| a.lifeline == 1).unwrap();
        assert!((callee.bottom - 215.0).abs() < 1e-9);
    }

    /// FR-VIS-180: Enterprise Architect's bar lengths: 15 px below the
    /// last message, 10 px with no later message, 11 px for the bar a self
    /// message returns into; an asynchronous call ends the sender's bar
    /// and a later call to it starts a new one at level 0.
    #[test]
    fn fr_vis_180_enterprise_architect_bar_lengths() {
        let l = lines(3);
        let mut async_call = msg(0, 2, 345.0, MessageSort::Call);
        async_call.synchronous = false;
        let layout = layout_sequence(
            &l,
            &[
                msg(0, 1, 135.0, MessageSort::Call),
                msg(1, 2, 170.0, MessageSort::Call),
                msg(2, 2, 205.0, MessageSort::Call),
                msg(2, 1, 240.0, MessageSort::Reply),
                msg(1, 1, 275.0, MessageSort::Call),
                msg(1, 0, 310.0, MessageSort::Reply),
                async_call,
                msg(2, 0, 380.0, MessageSort::Call),
                msg(0, 1, 415.0, MessageSort::Call),
            ],
            &SequenceOptions::default(),
        );
        let bars = |line: usize| -> Vec<(u32, f64, f64)> {
            let mut v: Vec<_> = layout
                .activations
                .iter()
                .filter(|a| a.lifeline == line)
                .map(|a| (a.level, a.top, a.bottom))
                .collect();
            v.sort_by(|x, y| x.1.total_cmp(&y.1));
            v
        };
        // Probe diagram "Activations" in Enterprise Architect 17.2.
        assert_eq!(bars(0), [(0, 135.0, 360.0), (0, 380.0, 430.0)]);
        assert_eq!(
            bars(1),
            [(0, 135.0, 325.0), (1, 290.0, 301.0), (0, 415.0, 425.0)]
        );
        assert_eq!(
            bars(2),
            [(0, 170.0, 255.0), (1, 220.0, 231.0), (0, 345.0, 430.0)]
        );
    }

    /// FR-VIS-241: a self message loops to the right and returns into a
    /// short nested activation.
    #[test]
    fn fr_vis_241_self_message_loop() {
        let l = lines(1);
        let o = SequenceOptions::default();
        let layout = layout_sequence(&l, &[msg(0, 0, 100.0, MessageSort::Call)], &o);
        let r = &layout.routes[0];
        assert_eq!(r.len(), 4);
        assert!(r[1].x > r[0].x && (r[3].y - 115.0).abs() < 1e-9);
        // The loop reaches 40 px out from the bar it leaves.
        assert!((r[1].x - r[0].x - 40.0).abs() < 1e-9);
        assert!(layout.activations.iter().any(|a| a.level == 1));
    }

    /// FR-VIS-180: a bar never ends level with a bar nested in it, also
    /// when the nested one (a callback or a self message) is the last
    /// message of the group.
    #[test]
    fn fr_vis_180_outer_bar_encloses_nested_bars() {
        let l = lines(2);
        let o = SequenceOptions::default();
        for messages in [
            vec![
                msg(0, 1, 100.0, MessageSort::Call),
                msg(1, 0, 150.0, MessageSort::Call),
            ],
            vec![
                msg(0, 1, 100.0, MessageSort::Call),
                msg(1, 1, 150.0, MessageSort::Call),
            ],
        ] {
            let layout = layout_sequence(&l, &messages, &o);
            let nested: Vec<_> = layout.activations.iter().filter(|a| a.level == 1).collect();
            assert_eq!(nested.len(), 1);
            let inner = nested[0];
            let outer = layout
                .activations
                .iter()
                .find(|a| a.lifeline == inner.lifeline && a.level == 0)
                .unwrap();
            assert!((outer.bottom - (inner.bottom + o.tail)).abs() < 1e-9);
        }
    }

    /// FR-UML-186, FR-VIS-179: a delete message ends the lifeline.
    #[test]
    fn fr_uml_186_delete_destroys_the_target() {
        let l = lines(2);
        let layout = layout_sequence(
            &l,
            &[
                msg(0, 1, 100.0, MessageSort::Call),
                msg(0, 1, 150.0, MessageSort::Delete),
            ],
            &SequenceOptions::default(),
        );
        // The delete opens a 10 px activation; the cross is 30 px below
        // it (`exampleofasequencediagram.png`).
        assert_eq!(layout.destroyed[1], Some(190.0));
        assert!(
            layout
                .activations
                .iter()
                .filter(|a| a.lifeline == 1)
                .all(|a| a.bottom <= 190.0)
        );
        assert!(layout.activations.iter().any(|a| a.lifeline == 1
            && (a.top - 150.0).abs() < 1e-9
            && (a.bottom - 160.0).abs() < 1e-9));
        assert_eq!(layout.routes[1][1].x, 295.0);
    }

    /// FR-UML-192: a message from a lifeline outside the call chain starts
    /// a new group.
    #[test]
    fn fr_uml_192_numbering_by_group() {
        let l = lines(3);
        let layout = layout_sequence(
            &l,
            &[
                msg(0, 1, 100.0, MessageSort::Call),
                msg(1, 2, 130.0, MessageSort::Call),
                msg(2, 0, 200.0, MessageSort::Call),
                msg(0, 1, 260.0, MessageSort::Call),
            ],
            &SequenceOptions::default(),
        );
        assert_eq!(layout.numbers, ["1.0", "1.1", "1.2", "1.3"]);
        let mut grouped = msg(1, 0, 300.0, MessageSort::Call);
        grouped.flags.new_group = true;
        let layout = layout_sequence(
            &l,
            &[msg(0, 1, 100.0, MessageSort::Call), grouped],
            &SequenceOptions::default(),
        );
        assert_eq!(layout.numbers, ["1.0", "2.0"]);
    }

    proptest! {
        /// Every activation lies on its lifeline's stem with a positive
        /// height, and every message route starts and ends at its y.
        #[test]
        fn activations_stay_on_their_stems(
            raw in proptest::collection::vec((0usize..4, 0usize..4, 0u8..4, any::<bool>()), 0..25)
        ) {
            let l = lines(4);
            let messages: Vec<SequenceMessage> = raw
                .iter()
                .enumerate()
                .map(|(i, &(a, b, sort, group))| {
                    let sort = match sort {
                        0 => MessageSort::Call,
                        1 => MessageSort::Reply,
                        2 => MessageSort::Create,
                        _ => MessageSort::Delete,
                    };
                    #[expect(clippy::cast_precision_loss, reason = "small test counts")]
                    let mut m = msg(a, b, 80.0 + 20.0 * i as f64, sort);
                    m.flags.new_group = group;
                    m
                })
                .collect();
            let layout = layout_sequence(&l, &messages, &SequenceOptions::default());
            for a in &layout.activations {
                prop_assert!(a.bottom >= a.top);
                prop_assert!(a.top >= 60.0 && a.bottom <= 600.0);
            }
            for (route, m) in layout.routes.iter().zip(&messages) {
                prop_assert!((route[0].y - m.y).abs() < 1e-9);
            }
            prop_assert_eq!(layout.numbers.len(), messages.len());
        }
    }
}
