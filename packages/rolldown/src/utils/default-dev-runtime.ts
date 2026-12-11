// defined in the build step
declare const __RUNTIME_STRING__: string | undefined;
declare const __COMMON_RUNTIME_STRING__: string | undefined;

export function getDefaultDevRuntime(host = 'localhost', port = 3000): string {
  // Only `build.ts` can fill the constant. See internal-docs/dev-engine/implementation.md
  if (typeof __RUNTIME_STRING__ === 'undefined') {
    throw new Error(
      'The default dev runtime exists only in the built package. Run `just build-rolldown` and import `rolldown`, not its source.',
    );
  }
  return __RUNTIME_STRING__.replaceAll('$ADDR', `${host}:${port}`);
}

// MARK: - Rollipop
/**
 * Prepends the common dev runtime (the ES5 `DevRuntime` class) to a custom `implement`.
 *
 * Upstream stopped injecting it (rolldown#11776) and expects a custom implementation to bring
 * its own copy. Rollipop's HMR runtime extends the injected `DevRuntime`, and the fork keeps the
 * ES5 copy for Hermes, so the fork keeps injecting it before a custom implementation.
 * See internal-docs/dev-engine/implementation.md.
 */
export function withCommonDevRuntime(implement: string): string {
  if (typeof __COMMON_RUNTIME_STRING__ === 'undefined') {
    throw new Error(
      'The common dev runtime exists only in the built package. Run `just build-rolldown` and import `rolldown`, not its source.',
    );
  }
  return `${__COMMON_RUNTIME_STRING__}\n${implement}`;
}
