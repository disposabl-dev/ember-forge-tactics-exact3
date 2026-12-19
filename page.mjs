export default {
  name: 'ember-forge-tactics-exact3',
  package: 'ember-forge-tactics-exact3',
  title: 'Ember Forge Tactics (Exact 3)',
  tier: 'simple',
  html: 'web/index.html',
  seed: 5004,
  shaders: '2D grid dungeon tactics with knight, basalt grid and forge sentinel in fixture.wasm',
  start: options => ({ paused: !!options.paused, attack: options.attack ?? 10 }),
  keys: {
    ArrowLeft: 'left', KeyA: 'left',
    ArrowRight: 'right', KeyD: 'right',
    ArrowUp: 'up', KeyW: 'up',
    ArrowDown: 'down', KeyS: 'down',
    Space: 'strike',
  },
  namesHeld: {
    nightly: ['Args', 'Entity', 'Pose', 'Quat', 'Shape', 'Sprite', 'Vec3'],
    stable: ['Args', 'Entity', 'Pose', 'Quat', 'Shape', 'Sprite', 'Vec3', 'WorldPose'],
  },
  allowances: { stable: { sort: 4_091 } },
};
