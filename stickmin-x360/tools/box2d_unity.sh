#!/bin/sh
# box2d_unity.sh DIR: the limits and filters Unity 2022.3 builds its Box2D with (Physics2DSettings of the game).
set -e
cd "$1"
sed -i 's/^#define b2_maxTranslation\t.*/#define b2_maxTranslation			(100.0f * b2_lengthUnitsPerMeter)/; s/^#define b2_maxRotation\t.*/#define b2_maxRotation				(2.0f * b2_pi)/' include/box2d/b2_common.h
# discrete bodies tunnel, even through static ones
sed -i 's/IsBullet() || type[AB] != b2_dynamicBody;/IsBullet();/' src/dynamics/b2_world.cpp
# triggers also meet kinematic bodies; the contact filter leaves out the rest
sed -i 's/if (m_type != b2_dynamicBody && other->m_type != b2_dynamicBody)/if (m_type == b2_staticBody \&\& other->m_type == b2_staticBody)/' src/dynamics/b2_body.cpp
grep -q '100.0f' include/box2d/b2_common.h && grep -q '(2.0f \* b2_pi)' include/box2d/b2_common.h
! grep -q 'IsBullet() ||' src/dynamics/b2_world.cpp
grep -q 'm_type == b2_staticBody && other' src/dynamics/b2_body.cpp
