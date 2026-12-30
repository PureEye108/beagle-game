// The Beagle Game as a library (written in Rust). Call everything on the main thread.
#pragma once
#include <stdbool.h>
#include <stdint.h>

/// First: the MTKView, its size in pixels and its scale.
void quad_prepare(void *view, int32_t w, int32_t h, float scale);
/// Second: makes the game.
void beagle_main(void);
/// One picture, from draw(in:) of the view.
void quad_frame(int32_t w, int32_t h);
/// phase: 0 down, 1 moved, 2 up, 3 cancelled; position in pixels.
void quad_touch(int32_t phase, uint64_t id, float x, float y);
void quad_pause(bool on);
void snd_pause(bool on);
