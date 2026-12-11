# runtime-extra-dev-common.js

This file is transformed by `swc` to ES5.

https://play.swc.rs/?version=1.15.33&config=H4sIAAAAAAAAA12OMQ7CMAxF956iyszKwoaQ2EC9gkkNMqRNZDsVqOrdMW1AKpv9nr%2F8x6qu3V2829WjjbYkYEH%2B7Ubk1Ss8jTj0HYhnSupmOW2WjALfUOcL2boCQ4yCxq4QBAt7IKZDAJEzdCgmlfPXGc1dUoq9rL6jNvkSyM%2B5I2Fo18FPZ6YBFBe5l4ZjQlb6%2BzBVpbEjOcU2Byy6mt41VRhXBwEAAA%3D%3D&code=H4sIAAAAAAAAAwMAAAAAAAAAAAA%3D

After regenerating, keep the Rollipop patch (`MARK: - Rollipop`) in `loadLazyChunk`: it calls
`import()` through `new Function` because Hermes cannot parse an `import()` expression. The test
"the ES5 common runtime has no import() expression" in `packages/rolldown/tests/dev/dev-runtime.test.ts`
fails if the patch is lost.
