import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter_scene_rapier/flutter_scene_rapier.dart';
import 'package:scene/physics.dart';
import 'package:test/test.dart';
import 'package:vector_math/vector_math.dart';

void main() {
  late RapierWorld world;

  setUp(() {
    world = RapierWorld(gravity: Vector3.zero());
  });
  tearDown(() => world.dispose());

  int body({double mass = 0, BodyType type = BodyType.dynamic_}) => world
      .createBody(target: SimplePoseTarget(), type: type, additionalMass: mass);

  final box = BoxShape(halfExtents: Vector3.all(1));

  test(
    'body mass follows collider and additional mass changes before step',
    () {
      final handle = body(mass: 2);
      expect(world.readBodyMass(handle), closeTo(2, 1e-5));
      final a = world.createColliders(handle, box).single;
      final b = world
          .createColliders(
            handle,
            box,
            material: const PhysicsMaterial(density: 2),
          )
          .single;
      expect(world.readColliderMass(a), closeTo(8, 1e-5));
      expect(world.readColliderMass(b), closeTo(16, 1e-5));
      expect(world.readBodyMass(handle), closeTo(26, 1e-5));

      world.setColliderMaterial(a, const PhysicsMaterial(density: 3));
      expect(world.readColliderMass(a), closeTo(24, 1e-5));
      expect(world.readBodyMass(handle), closeTo(42, 1e-5));

      world.setBodyAdditionalMass(handle, 5);
      expect(world.readBodyMass(handle), closeTo(45, 1e-5));

      world.destroyCollider(b);
      expect(world.readBodyMass(handle), closeTo(29, 1e-5));
      expect(() => world.readColliderMass(b), throwsStateError);
      world.step(1 / 60);
      expect(world.readBodyMass(handle), closeTo(29, 1e-5));

      world.destroyCollider(a);
      expect(world.readBodyMass(handle), closeTo(5, 1e-5));
      world.destroyBody(handle);
      expect(() => world.readBodyMass(handle), throwsStateError);
    },
  );

  test(
    'replacement shape and density agree with immediate impulse response',
    () {
      final handle = body();
      final collider = world.createColliders(handle, box).single;
      world.setColliderMaterial(collider, const PhysicsMaterial(density: 2));
      expect(world.readBodyMass(handle), closeTo(16, 1e-5));
      world.applyImpulse(handle, Vector3(16, 0, 0));
      expect(world.readBodyLinearVelocity(handle).x, closeTo(1, 1e-5));

      world.destroyCollider(collider);
      final replacement = world
          .createColliders(handle, BoxShape(halfExtents: Vector3(2, 1, 1)))
          .single;
      expect(world.readColliderMass(replacement), closeTo(16, 1e-5));
      expect(world.readBodyMass(handle), closeTo(16, 1e-5));
      world.applyImpulse(handle, Vector3(16, 0, 0));
      expect(world.readBodyLinearVelocity(handle).x, closeTo(2, 1e-5));
    },
  );

  test('zero-density collider can be queried at another density', () {
    final handle = body();
    final collider = world
        .createColliders(
          handle,
          box,
          material: const PhysicsMaterial(density: 0),
        )
        .single;
    expect(world.readBodyMass(handle), 0);
    expect(world.readColliderMass(collider), 0);
    expect(world.readColliderMass(collider, density: 2), closeTo(16, 1e-5));
    expect(world.readColliderMass(collider), 0);
    expect(world.readBodyMass(handle), 0);
    expect(
      () => world.readColliderMass(collider, density: -1),
      throwsArgumentError,
    );
  });

  test('fixed and kinematic body mass is not inverse effective mass', () {
    for (final type in [BodyType.fixed, BodyType.kinematic]) {
      final handle = body(type: type);
      world.createColliders(handle, box);
      expect(world.readBodyMass(handle), closeTo(8, 1e-5));
      world.setBodyKind(handle, BodyType.dynamic_);
      expect(world.readBodyMass(handle), closeTo(8, 1e-5));
    }
  });

  test('unmounted and compound shape queries leave live world unchanged', () {
    final handle = body(mass: 3);
    final compound = CompoundShape(
      children: [
        CompoundChild(shape: box, localPose: Matrix4.identity()),
        CompoundChild(
          shape: const SphereShape(radius: 1),
          localPose: Matrix4.translation(Vector3(5, 0, 0)),
        ),
      ],
    );
    final expected = 2 * (8 + 4 * math.pi / 3);
    final before = world.snapshot();
    expect(
      world.computeShapeMass(compound, density: 2),
      closeTo(expected, 1e-4),
    );
    expect(world.snapshot(), orderedEquals(before));
    expect(world.readBodyMass(handle), closeTo(3, 1e-5));
    final colliders = world.createColliders(
      handle,
      compound,
      material: const PhysicsMaterial(density: 2),
    );
    expect(colliders, hasLength(2));
    expect(world.readBodyMass(handle), closeTo(expected + 3, 1e-4));
    expect(
      () => world.computeShapeMass(box, density: double.nan),
      throwsArgumentError,
    );
  });

  test('rejected shape is not mistaken for zero mass', () {
    final hull = ConvexHullShape(points: Float32List.fromList([0, 0, 0]));
    expect(() => world.computeShapeMass(hull, density: 1), throwsStateError);
  });
}
