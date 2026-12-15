// Three.js source subset example: converted by
// `renderer three-convert examples/three/source-scene.js`.
import * as THREE from "three";

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x1a2332);
scene.fog = new THREE.Fog(0x1a2332, 8, 20);

const camera = new THREE.PerspectiveCamera(45, 16 / 9, 0.1, 100);
camera.position.set(0, 2.4, 8);
camera.lookAt(0, 0.8, 0);

const ambient = new THREE.AmbientLight(0xffffff, 0.35);
scene.add(ambient);
const sun = new THREE.DirectionalLight(0xffffff, 1.7);
sun.position.set(3, 5, 2);
sun.castShadow = true;
scene.add(sun);

const groundMaterial = new THREE.MeshStandardMaterial({ color: 0x445566, roughness: 0.95 });
const ground = new THREE.Mesh(new THREE.PlaneGeometry(12, 12), groundMaterial);
ground.name = "ground";
ground.rotation.set(-Math.PI / 2, 0, 0);
ground.receiveShadow = true;
scene.add(ground);

const pillarGeometry = new THREE.CylinderGeometry(0.16, 0.2, 1.6);
const pillarMaterial = new THREE.MeshStandardMaterial({ color: 0xcc8844, roughness: 0.55 });
for (let i = 0; i < 5; i++) {
  const pillar = new THREE.Mesh(pillarGeometry, pillarMaterial);
  pillar.name = `pillar-${i}`;
  pillar.position.set(-2.4 + i * 1.2, 0.8, 0);
  pillar.castShadow = true;
  scene.add(pillar);
}

const orb = new THREE.Mesh(
  new THREE.SphereGeometry(0.45),
  new THREE.MeshPhysicalMaterial({ color: 0x3488ff, roughness: 0.15, clearcoat: 0.8 })
);
orb.name = "orb";
orb.position.set(0, 2.2, 0);
scene.add(orb);

const renderer = new THREE.WebGLRenderer();
function animate() {
  requestAnimationFrame(animate);
  orb.rotation.y += 0.01;
  renderer.render(scene, camera);
}
animate();
