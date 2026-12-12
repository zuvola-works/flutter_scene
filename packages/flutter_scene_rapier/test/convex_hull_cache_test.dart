import 'dart:typed_data';

import 'package:flutter_scene_rapier/flutter_scene_rapier.dart';
import 'package:scene/physics.dart';
import 'package:test/test.dart';
import 'package:vector_math/vector_math.dart';

void main() {
  test(
    'identical hulls keep independent query and collider lifetimes',
    () async {
      await RapierWorld.ensureInitialized();
      final world = RapierWorld(gravity: Vector3.zero());
      addTearDown(world.dispose);

      final points = Float32List.fromList([
        for (final x in [-1.0, 1.0])
          for (final y in [-1.0, 1.0])
            for (final z in [-1.0, 1.0]) ...[x, y, z],
      ]);
      int addBody(double z) => world.createBody(
        target: SimplePoseTarget(translation: Vector3(0, 0, z)),
        type: BodyType.fixed,
      );
      final a = addBody(5);
      final b = addBody(10);
      final near = world
          .createColliders(a, ConvexHullShape(points: points))
          .single;
      final far = world
          .createColliders(
            b,
            ConvexHullShape(points: Float32List.fromList(points)),
            isTrigger: true,
          )
          .single;
      expect(near, isNot(far));

      final ray = Ray.originDirection(Vector3.zero(), Vector3(0, 0, 1));
      world.step(1 / 60);
      expect(world.raycast(ray)!.distance, closeTo(4, 1e-3));
      expect(world.raycastAll(ray, includeTriggers: true), hasLength(2));

      // Rebuilding or deleting one collider must not mutate the other.
      world.destroyCollider(near);
      final replacement = world
          .createColliders(a, BoxShape(halfExtents: Vector3.all(0.5)))
          .single;
      expect(replacement, isNot(near));
      world.step(1 / 60);
      expect(world.raycast(ray)!.distance, closeTo(4.5, 1e-3));

      world.destroyBody(a);
      world.step(1 / 60);
      expect(world.raycast(ray), isNull);
      expect(
        world.raycast(ray, includeTriggers: true)!.distance,
        closeTo(9, 1e-3),
      );

      world.destroyCollider(far);
      world.step(1 / 60);
      expect(world.raycast(ray, includeTriggers: true), isNull);
      world.createColliders(b, ConvexHullShape(points: points));
      world.step(1 / 60);
      expect(world.raycast(ray)!.distance, closeTo(9, 1e-3));
    },
  );
}
