use bevy::prelude::*;

use crate::tile::port::{PortKind, Ports};

#[derive(Component, Default)]
pub struct Splitter {
    pub next_output: usize,
}

pub fn update_splitters (
    mut splitters: Query<(&mut Splitter, &mut Ports)>,
) {
    for (mut splitter, mut ports) in &mut splitters {
        let port_count = ports.0.len();
        if port_count == 0 {
            continue;
        }

        for in_index in 0..port_count {
            if ports.0[in_index].kind != PortKind::Input {
                continue;
            }
            let Some(item) = ports.0[in_index].slot else {
                continue;
            };
            
            let mut placed = false;
            for offset in 0..port_count {
                let out_index = (splitter.next_output + offset) % port_count;
                let out_port = &mut ports.0[out_index];

                if out_port.kind == PortKind::Output && out_port.slot.is_none() {
                    out_port.slot = Some(item);
                    splitter.next_output = (out_index + 1) % port_count;
                    placed = true;
                    break;
                }
            }

            if placed {
                ports.0[in_index].slot = None;
            }
        }
    }
}