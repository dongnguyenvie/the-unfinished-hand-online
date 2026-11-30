# Main-thread CPU profiles

**low town** (trace, main thread): 20006 ms, GC 13.7 ms, 0 tasks over 50 ms.

| self ms | % window | event |
| --: | --: | --- |
| 269.1 | 1.3 | FunctionCall |
| 43.7 | 0.2 | ThreadControllerImpl::RunTask |
| 37.8 | 0.2 | Commit |
| 24.8 | 0.1 | Blink.PrePaint.UpdateTime |
| 21.5 | 0.1 | v8.callFunction |
| 21 | 0.1 | RunTask |
| 10.9 | 0.1 | RunMicrotasks |
| 8.9 | 0 | Blink.Accessibility.UpdateTime |
| 8.8 | 0 | PageAnimator::serviceScriptedAnimations |
| 8.2 | 0 | AsyncTask Run |
| 7.9 | 0 | WebFrameWidgetImpl::UpdateLifecycle |
| 7.8 | 0 | Blink.Paint.UpdateTime |
| 6.6 | 0 | BlinkScheduler_PerformMicrotaskCheckpoint |
| 4.1 | 0 | WebFrameWidgetImpl::BeginMainFrame |
| 3.4 | 0 | TimerFire |
| 3.3 | 0 | UpdateLayer |
| 3.3 | 0 | Receive mojo message |
| 3.2 | 0 | LocalFrameView::RunPaintLifecyclePhase |
| 3 | 0 | Blink.Animate.UpdateTime |
| 2.9 | 0 | V8.GC_MC_INCREMENTAL |

No task over 50 ms.

**low boss** (trace, main thread): 20003 ms, GC 31.5 ms, 0 tasks over 50 ms.

| self ms | % window | event |
| --: | --: | --- |
| 385.8 | 1.9 | FunctionCall |
| 343.5 | 1.7 | Document::recalcStyle |
| 151 | 0.8 | PaintArtifactCompositor::Update |
| 81.3 | 0.4 | ThreadControllerImpl::RunTask |
| 47.6 | 0.2 | Blink.PrePaint.UpdateTime |
| 45.6 | 0.2 | Commit |
| 43.7 | 0.2 | RunMicrotasks |
| 41.8 | 0.2 | Receive mojo message |
| 37.9 | 0.2 | Paint |
| 32.2 | 0.2 | LocalFrameView::performLayout |
| 24 | 0.1 | v8.callFunction |
| 23.6 | 0.1 | RunTask |
| 22.2 | 0.1 | Blink.Accessibility.UpdateTime |
| 20.9 | 0.1 | AnimationTimeline::serviceAnimations |
| 20.2 | 0.1 | HitTest |
| 20 | 0.1 | LocalFrameView::RunPaintLifecyclePhase |
| 14.7 | 0.1 | LocalFrameView::UpdateStyleAndLayout |
| 13.9 | 0.1 | Blink.CompositingInputs.UpdateTime |
| 12.4 | 0.1 | Blink.Paint.UpdateTime |
| 12.3 | 0.1 | UpdateLayer |

No task over 50 ms.
