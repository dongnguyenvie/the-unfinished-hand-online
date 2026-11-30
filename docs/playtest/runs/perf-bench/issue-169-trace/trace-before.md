# Main-thread CPU profiles

**low town** (trace, main thread): 20008 ms, GC 14.6 ms, 0 tasks over 50 ms.

| self ms | % window | event |
| --: | --: | --- |
| 347 | 1.7 | FunctionCall |
| 50.6 | 0.3 | ThreadControllerImpl::RunTask |
| 45.1 | 0.2 | Commit |
| 27.2 | 0.1 | Blink.PrePaint.UpdateTime |
| 26 | 0.1 | RunTask |
| 25.5 | 0.1 | v8.callFunction |
| 13.6 | 0.1 | RunMicrotasks |
| 10.3 | 0.1 | Blink.Accessibility.UpdateTime |
| 9.9 | 0 | PageAnimator::serviceScriptedAnimations |
| 9.4 | 0 | WebFrameWidgetImpl::UpdateLifecycle |
| 9 | 0 | Blink.Paint.UpdateTime |
| 8.5 | 0 | AsyncTask Run |
| 8.1 | 0 | BlinkScheduler_PerformMicrotaskCheckpoint |
| 5.9 | 0 | WebFrameWidgetImpl::BeginMainFrame |
| 4.6 | 0 | UpdateLayer |
| 4.1 | 0 | TimerFire |
| 4 | 0 | Receive mojo message |
| 3.8 | 0 | LocalFrameView::RunPaintLifecyclePhase |
| 3.6 | 0 | TimerBase::run |
| 3.1 | 0 | Blink.Animate.UpdateTime |

No task over 50 ms.

**low boss** (trace, main thread): 20007 ms, GC 35.5 ms, 0 tasks over 50 ms.

| self ms | % window | event |
| --: | --: | --- |
| 507.7 | 2.5 | FunctionCall |
| 483.5 | 2.4 | Document::recalcStyle |
| 209.2 | 1 | PaintArtifactCompositor::Update |
| 94.5 | 0.5 | ThreadControllerImpl::RunTask |
| 63.5 | 0.3 | Blink.PrePaint.UpdateTime |
| 59.2 | 0.3 | Commit |
| 51.9 | 0.3 | RunMicrotasks |
| 45.2 | 0.2 | Paint |
| 42.8 | 0.2 | Receive mojo message |
| 40.3 | 0.2 | LocalFrameView::performLayout |
| 33.6 | 0.2 | v8.callFunction |
| 29 | 0.1 | RunTask |
| 25.7 | 0.1 | AnimationTimeline::serviceAnimations |
| 25.6 | 0.1 | LocalFrameView::RunPaintLifecyclePhase |
| 25.4 | 0.1 | Blink.Accessibility.UpdateTime |
| 23.3 | 0.1 | HitTest |
| 19 | 0.1 | Blink.CompositingInputs.UpdateTime |
| 18.8 | 0.1 | LocalFrameView::UpdateStyleAndLayout |
| 17.5 | 0.1 | Document::updateStyle |
| 15.9 | 0.1 | UpdateLayer |

No task over 50 ms.
